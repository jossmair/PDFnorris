use super::*;
use pdfcraft_cos::Stream;
use std::ops::Range;

#[derive(Clone, Copy)]
pub enum Order {
    Front,
    Forward,
    Backward,
    Back,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Added(usize),
    Native(usize),
}

fn unsafe_scope() -> EditError {
    EditError::Invalid("Cette image partage un masque ou un état graphique avec d’autres objets.".into())
}

// Only cross boundaries where the page graphics state is restored. A shared
// clip, text object or marked sequence must travel as one indivisible unit.
fn units(ops: &[Op], independent_color: bool) -> Result<Vec<Range<usize>>, EditError> {
    let mut groups = Vec::new();
    let (mut depth, mut marked, mut text, mut path, mut dirty) = (0usize, 0usize, false, false, false);
    let mut start = 0;
    for (i, o) in ops.iter().enumerate() {
        match o.op.as_slice() {
            b"q" => depth += 1,
            b"Q" => depth = depth.checked_sub(1).ok_or_else(unsafe_scope)?,
            b"BMC" | b"BDC" => marked += 1,
            b"EMC" => marked = marked.checked_sub(1).ok_or_else(unsafe_scope)?,
            b"BT" => text = true,
            b"ET" => text = false,
            b"m" | b"re" | b"l" | b"c" | b"v" | b"y" | b"h" => path = true,
            b"S" | b"s" | b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*" | b"n" => path = false,
            // An ordinary sampled image supplies its own colours. A preceding
            // border's colour is irrelevant, unlike a clip or transform.
            b"g" | b"G" | b"rg" | b"RG" | b"k" | b"K" if independent_color => continue,
            b"Do" | b"sh" => {}
            _ if depth == 0 && !text => dirty = true,
            _ => {}
        }
        if depth == 0 && marked == 0 && !text && !path && !dirty {
            groups.push(start..i + 1);
            start = i + 1;
        }
    }
    if depth != 0 || marked != 0 || text || path {
        return Err(unsafe_scope());
    }
    if start < ops.len() {
        return Err(unsafe_scope());
    }
    Ok(groups)
}

pub fn reorder(doc: &mut Document, page: usize, source: Source, order: Order) -> Result<Option<Source>, EditError> {
    let p = page_of(doc, page)?;
    let list = crate::contents(doc, &p)?;
    let mut budget = crate::ISOLATION_MAX_BYTES;
    let mut data = Vec::new();
    let mut ranges = Vec::new();
    let mut pos = 0;
    for obj in &list {
        let resolved = doc.resolve(obj);
        let Object::Stream(stream) = &*resolved else { return Err(unsafe_scope()) };
        let bytes = stream.decoded_within(budget).map_err(|_| unsafe_scope())?;
        budget = budget.checked_sub(bytes.len() + 1).ok_or_else(unsafe_scope)?;
        ranges.push(pos..pos + bytes.len());
        pos += bytes.len() + 1;
        data.push(bytes);
    }
    let pieces = Pieces::join(&data);
    let parsed = pieces.parse();
    if parsed.skipped != 0 || parsed.ops.len() > crate::ISOLATION_MAX_OPS {
        return Err(unsafe_scope());
    }
    let ops = &parsed.ops;

    let images = page_images(doc, page)?;
    let added = |d: &Document| crate::list_added(d).into_iter().filter(|a| a.page == page);
    let id = match source {
        Source::Added(i) => {
            let item = added(doc).nth(i).ok_or_else(unsafe_scope)?;
            if !matches!(item.content, crate::Content::Image(_)) {
                return Err(unsafe_scope());
            }
            images.iter().position(|im| list[im.stream].as_ref() == Some(item.obj)).ok_or_else(unsafe_scope)?
        }
        Source::Native(i) => i,
    };
    let img = images.get(id).ok_or_else(unsafe_scope)?;
    let independent_color = !img.is_form
        && img
            .object
            .is_some_and(|id| doc.get(id).as_dict().is_some_and(|dict| dict.get(b"ColorSpace").is_some() && dict.get(b"ImageMask").is_none()));
    let groups = units(ops, independent_color)?;
    let k = groups.iter().position(|g| g.contains(&img.op)).ok_or_else(unsafe_scope)?;
    let g = groups[k].clone();
    // Tagged PDFs wrap a self-contained placement in BDC/BMC ... EMC.
    // Check the graphics inside, but move the entire tag with its MCID.
    let mut inner = g.clone();
    while inner.len() >= 2 && matches!(ops[inner.start].op.as_slice(), b"BDC" | b"BMC") && ops[inner.end - 1].is("EMC") {
        inner.start += 1;
        inner.end -= 1;
    }
    if inner.len() < 3
        || !ops[inner.start].is("q")
        || !ops[inner.end - 1].is("Q")
        || g.clone().any(|i| {
            i != img.op
                && matches!(ops[i].op.as_slice(), b"BT" | b"Do" | b"BI" | b"sh" | b"S" | b"s" | b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*")
        })
    {
        return Err(unsafe_scope());
    }
    let boundary = match order {
        Order::Front => groups.len(),
        Order::Forward => (k + 2).min(groups.len()),
        Order::Backward => k.saturating_sub(1),
        Order::Back => 0,
    };
    if boundary == k || boundary == k + 1 {
        return Ok(None);
    }
    let start = |i: usize| {
        if i == groups.len() {
            return pos;
        }
        let op = groups[i].start;
        let x = ops[op].span.start;
        let stream = pieces.piece_of(x);
        if op == 0 || ops[op - 1].span.end <= ranges[stream].start { ranges[stream].start } else { x }
    };
    let (a, b, d) = (start(k), start(k + 1), start(boundary));
    let order = if d < a { [0..d, a..b, d..a, b..pos] } else { [0..a, b..d, a..b, d..pos] };
    let mut out = Vec::new();
    for span in order {
        for (i, r) in ranges.iter().enumerate() {
            let lo = r.start.max(span.start);
            let hi = r.end.min(span.end);
            if lo >= hi {
                continue;
            }
            if lo == r.start && hi == r.end {
                out.push(list[i].clone());
                continue;
            }
            let resolved = doc.resolve(&list[i]);
            let dict = resolved.as_dict().ok_or_else(unsafe_scope)?;
            if dict.iter().any(|(key, _)| !matches!(key.as_slice(), b"Length" | b"Filter" | b"DecodeParms")) {
                return Err(unsafe_scope());
            }
            out.push(Object::Ref(doc.add(Object::Stream(Stream::flate(Dict::new(), &pieces.data()[lo..hi])))));
        }
    }
    doc.update_dict(p.obj, |dict| dict.set(b"Contents".to_vec(), Object::Array(out)))?;
    let mut expected = images;
    let at = expected.iter().filter(|im| ops[im.op].span.start < d).count() - usize::from(d > b);
    let moved = expected.remove(id);
    expected.insert(at, moved);
    let after = page_images(doc, page)?;
    if after.len() != expected.len()
        || after.iter().zip(&expected).any(|(l, r)| l.name != r.name || l.matrix != r.matrix || l.visible_rect != r.visible_rect)
    {
        return Err(unsafe_scope());
    }
    Ok(Some(match source {
        Source::Native(_) => Source::Native(at),
        Source::Added(_) => Source::Added(added(doc).position(|item| Some(item.obj) == list[expected[at].stream].as_ref()).ok_or_else(unsafe_scope)?),
    }))
}

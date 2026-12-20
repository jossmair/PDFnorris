//! Geometry-based regions and mixed-style rewriting of existing text.

use super::*;

struct RowFit {
    measured: f64,
    scale: f64,
    tracking: f64,
    size_factor: f64,
}

// Resolve ambiguous shared prefixes at a word boundary, including UTF-8.
pub(super) fn inserted_word(old: &str, new: &str) -> Option<std::ops::Range<usize>> {
    let extra = new.len().checked_sub(old.len())?;
    if !(1..=512).contains(&extra) {
        return None;
    }
    let prefix = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
    let suffix = old.bytes().rev().zip(new.bytes().rev()).take_while(|(a, b)| a == b).count();
    let first = old.len() - suffix;
    if first > prefix {
        return None;
    }
    for start in (first..=prefix.min(first + 512)).rev() {
        let Some(insert) = new.get(start..start + extra) else { continue };
        let word = insert.trim_matches(' ');
        if word.is_empty() || word.contains(char::is_whitespace) {
            continue;
        }
        let left = start + insert.len() - insert.trim_start_matches(' ').len();
        let right = left + word.len();
        if (left == 0 || new[..left].ends_with(char::is_whitespace)) && (right == new.len() || new[right..].starts_with(char::is_whitespace)) {
            return Some(left..right);
        }
    }
    None
}

fn same_plane(a: &TextLine, b: &TextLine) -> bool {
    let at = Matrix(a.origin.tm).then(&Matrix(a.origin.ctm));
    let bt = Matrix(b.origin.tm).then(&Matrix(b.origin.ctm));
    a.scope == b.scope
        && [0, 2].iter().all(|axis| {
            let ax = at.0.get(*axis).copied().unwrap_or(0.0);
            let ay = at.0.get(axis + 1).copied().unwrap_or(0.0);
            let bx = bt.0.get(*axis).copied().unwrap_or(0.0);
            let by = bt.0.get(axis + 1).copied().unwrap_or(0.0);
            let al = ax.hypot(ay);
            let bl = bx.hypot(by);
            al > 0.0 && bl > 0.0 && (ax / al - bx / bl).abs() < 0.001 && (ay / al - by / bl).abs() < 0.001
        })
}

fn row_rect(row: &[usize], lines: &[TextLine]) -> Option<[f64; 4]> {
    row.iter().filter_map(|i| lines.get(*i)).map(|l| l.rect).reduce(union)
}

/// [`row_rect`] in its text's own frame ([`TextLine::frame_rect`]), so rows of turned text
/// compare along and across their baselines.
fn frame_row_rect(row: &[usize], lines: &[TextLine]) -> Option<[f64; 4]> {
    row.iter().filter_map(|i| lines.get(*i)).map(TextLine::frame_rect).reduce(union)
}

pub(super) fn group_blocks(doc: &Document, lines: &[TextLine]) -> Vec<TextBlock> {
    let revision = grouping_revision(doc);
    group_layout(lines, true, revision >= 1, revision >= 2)
}

/// Exporters currently represent a block with one style. Keep their style boundaries until
/// they support rich runs, while edit selection may encompass the complete visual region.
pub(super) fn group_reading_blocks(lines: &[TextLine]) -> Vec<TextBlock> {
    group_layout(lines, false, false, false)
}

/// Text-space units → user space along the baseline. It is the vertical scale ([`Origin::k`])
/// unless the text matrix stretches the glyphs, as an OCR layer fitting each word to the scan does.
fn across(line: &TextLine) -> f64 {
    let m = Matrix(line.origin.tm).then(&Matrix(line.origin.ctm)).0;
    let h = m[0].hypot(m[1]);
    if h.is_finite() && h > 1e-9 { h } else { line.origin.k }
}

fn run_calibration(line: &TextLine, nominal: f64) -> f64 {
    if nominal > 0.0 { ((line.rect[2] - line.rect[0]) / nominal).clamp(0.5, 2.0) } else { 1.0 }
}

impl TextLine {
    /// Width of one space when rebuilding this run with its native text state.
    pub fn edited_space_width(&self, doc: &Document, page: usize) -> Option<f64> {
        let p = page_dict(doc, page).ok()?;
        let resources = doc.dict(p.dict.get(b"Resources")?)?;
        let fonts = doc.dict(resources.get(b"Font")?)?;
        let metrics = Metrics::from_dict(doc, &doc.dict(fonts.get(self.font.as_bytes())?)?);
        let space = source_space(doc, &fonts, &metrics, self);
        let state = &self.origin.state;
        let size = state.font.as_ref()?.1;
        let width = |s: &str| source_width(&metrics, s, size, space, state.char_spacing, state.word_spacing) * state.scale * across(self);
        let advance = width(" ") * run_calibration(self, width(&self.text));
        (advance.is_finite() && advance > 0.0 && advance < self.size * 2.0).then_some(advance)
    }
}

/// Invisible text (rendering mode 3), as in an OCR layer over a scanned image.
fn invisible(line: &TextLine) -> bool {
    line.origin.state.render_mode == 3
}

fn same_style(a: &TextLine, b: &TextLine) -> bool {
    same_font(a, b.font.as_bytes(), b.face.as_deref())
        && a.base_font == b.base_font
        && a.bold == b.bold
        && a.italic == b.italic
        && a.color == b.color
        && (a.rotation() - b.rotation()).abs() < 0.01
        && (a.size - b.size).abs() < 0.01
}

fn group_layout(lines: &[TextLine], mixed: bool, rejoin_native: bool, separate_sections: bool) -> Vec<TextBlock> {
    // Tagged paragraphs keep superscript/subscript runs on their logical baseline.
    // Ts changes the glyph position, not the paragraph row that owns the run.
    let baseline = |line: &TextLine| line.frame_origin().1 - if line.scope.is_some() { line.origin.state.rise * line.origin.k } else { 0.0 };
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let joins = |row: &Vec<usize>| {
            row.last().and_then(|i| lines.get(*i)).is_some_and(|prev| {
                let gap = line.frame_rect()[0] - prev.frame_rect()[2];
                // OCR words (invisible text over a scan) join only across a word space: a wider gap
                // is a table cell or a tab stop, which a rewrite would close up.
                let scanned = !mixed || (invisible(prev) == invisible(line) && (!invisible(line) || gap < prev.size.max(line.size) * 0.6));
                scanned && prev.moved_group == line.moved_group
                && (mixed || same_style(prev, line))
                && same_plane(prev, line)
                && (baseline(prev) - baseline(line)).abs() < prev.size.min(line.size) * 0.2
                && gap >= -prev.size.min(line.size) * 0.2
                && gap < prev.size.max(line.size) * 1.5
                // Separate same-style text objects that merely touch or overlap, with no space
                // between them, are separate labels (for example a paragraph dragged against
                // another, #594). Style runs and words separated by a space or gap still join.
                && (prev.origin.bt_op == line.origin.bt_op
                    || gap > prev.size.min(line.size) * 0.01
                    || !same_style(prev, line)
                    || prev.text.ends_with(char::is_whitespace)
                    || line.text.starts_with(char::is_whitespace))
            })
        };
        // Native producers sometimes paint style runs after the following line.
        // Rejoin their original row without joining separately owned editor frames.
        // Bound the look-back so large documents keep linear grouping work.
        let matching = if mixed && rejoin_native {
            rows.iter().enumerate().rev().take(32).find(|(_, row)| joins(row)).map(|(i, _)| i)
        } else {
            rows.len().checked_sub(1).filter(|i| rows.get(*i).is_some_and(&joins))
        };
        if let Some(row) = matching.and_then(|i| rows.get_mut(i)) {
            row.push(i);
        } else {
            rows.push(vec![i]);
        }
    }
    let mut blocks: Vec<TextBlock> = Vec::new();
    for row in rows {
        let Some(first) = row.first().and_then(|i| lines.get(*i)) else { continue };
        let (Some(rect), Some(frame)) = (row_rect(&row, lines), frame_row_rect(&row, lines)) else { continue };
        let joins = blocks.last().is_some_and(|block| {
            let Some(prev_row) = block.rows.last() else { return false };
            let Some(prev) = prev_row.first().and_then(|i| lines.get(*i)) else { return false };
            if prev.moved_group != first.moved_group {
                return false;
            }
            let Some(pr) = frame_row_rect(prev_row, lines) else { return false };
            let gap = prev.frame_origin().1 - first.frame_origin().1;
            let tol = prev.size.max(first.size).max(1.0);
            let aligned =
                (pr[0] - frame[0]).abs() < tol || ((pr[0] + pr[2] - frame[0] - frame[2]) / 2.0).abs() < tol || (pr[2] - frame[2]).abs() < tol;
            // A wrapped bullet aligns with the body, not the marker.
            let hanging = mixed
                && prev.is_list_marker()
                && gap < tol * 1.6
                && prev_row
                    .get(1)
                    .and_then(|j| lines.get(*j))
                    .is_some_and(|body| (body.frame_rect()[0] - frame[0]).abs() < tol * 0.25 && same_style(body, first));
            if mixed && first.blank_before > 0 {
                let step = gap / (first.blank_before + 1) as f64;
                return same_plane(prev, first) && aligned && !invisible(first) && !invisible(prev) && (tol * 0.5..=tol * 3.).contains(&step);
            }
            // A well-separated heading starts a section. Keep its following instructions
            // together, but don't reflow the next section when an answer grows.
            let section_break = separate_sections
                && !prev.editor_paragraph
                && !first.editor_paragraph
                && !prev.bold
                && ((first.bold && gap >= tol * 1.65)
                    || (gap >= tol * 2.0
                        && prev_row.len() == 1
                        && row.len() == 1
                        && prev.text.split_whitespace().count() >= 2
                        && first.text.split_whitespace().count() >= 2));
            // OCR lines stay apart: the scan fixes where each one is, so they never rewrap together.
            (!mixed || !(invisible(prev) || invisible(first)))
                && !section_break
                && (mixed || same_style(prev, first))
                && same_plane(prev, first)
                && ((mixed && prev.editor_paragraph && first.editor_paragraph)
                    || ((aligned || hanging)
                        && first.size.min(prev.size) >= first.size.max(prev.size) * 0.4
                        && gap > first.size.min(prev.size) * 0.8
                        && gap < first.size.max(prev.size) * 2.5))
        });
        if !joins {
            blocks.push(TextBlock {
                text: String::new(),
                editor_text: String::new(),
                spans: Vec::new(),
                rect,
                base_font: first.base_font.clone(),
                size: first.size,
                bold: first.bold,
                italic: first.italic,
                color: first.color,
                rotation: first.rotation(),
                lines: Vec::new(),
                rows: Vec::new(),
                invisible: true,
            });
        }
        let Some(block) = blocks.last_mut() else { continue };
        let mut row_text = String::new();
        if !block.rows.is_empty() {
            if mixed {
                for _ in 0..first.blank_before {
                    block.rows.push(Vec::new());
                    block.editor_text.push('\n');
                }
            }
            block.editor_text.push('\n');
        }
        for &index in &row {
            let Some(line) = lines.get(index) else { continue };
            // Some producers position separate words without encoding a space.
            if let Some(prev) = block.lines.last().filter(|i| row.contains(i)).and_then(|i| lines.get(*i))
                && !row_text.ends_with(char::is_whitespace)
                && !line.text.starts_with(char::is_whitespace)
                && line.frame_rect()[0] - prev.frame_rect()[2] > line.size * 0.12
            {
                row_text.push(' ');
                block.editor_text.push(' ');
            }
            let start = block.editor_text.len();
            block.editor_text.push_str(&line.text);
            block.spans.push((start..block.editor_text.len(), index));
            row_text.push_str(&line.text);
            block.invisible &= line.origin.state.render_mode == 3;
            block.lines.push(index);
        }
        if !block.text.is_empty() {
            if block.text.ends_with('-') {
                block.text.pop();
            } else {
                block.text.push(' ');
            }
        }
        block.text.push_str(row_text.trim_matches(paragraph_separator));
        block.rect = union(block.rect, rect);
        block.rows.push(row);
    }
    blocks
}

/// Shape in the source or an explicitly registered matching full face. Never use interface fonts.
fn shape_source(
    doc: &Document,
    fonts: &Dict,
    name: &str,
    text: &str,
) -> Result<Option<(Vec<u8>, pdfcraft_fonts::source_shaping::ShapedRun, String)>, EditError> {
    if !pdfcraft_fonts::source_shaping::required(text) {
        return Ok(None);
    }
    let source =
        fonts.get(name.as_bytes()).and_then(|f| doc.dict(f)).ok_or_else(|| EditError::Invalid("the shaped text has no font resource".into()))?;
    let family = Metrics::from_dict(doc, &source).base_font;
    let mut candidates = vec![source];
    candidates.extend(
        fonts
            .iter()
            .filter_map(|(_, f)| doc.dict(f))
            .filter(|f| pdfcraft_fonts::embedding::face_key(&Metrics::from_dict(doc, f).base_font) == pdfcraft_fonts::embedding::face_key(&family)),
    );
    for font in candidates {
        if let Some(bytes) = pdfcraft_fonts::pdf::embedded_sfnt(doc, &font)
            && pdfcraft_fonts::embedding::covers(&bytes, text)
            && let Ok(shaped) = pdfcraft_fonts::source_shaping::shape(&bytes, text)
        {
            return Ok(Some((bytes, shaped, family)));
        }
    }
    Err(EditError::Invalid("complex text needs the complete source TrueType/OpenType face; load that font before editing".into()))
}

/// For each output row (a range of the draft's characters), whether it is exactly the source row
/// at the same position: the same characters, none of them inserted or changed by the edit.
fn untouched_rows(block: &TextBlock, draft: &str, rows: &[std::ops::Range<usize>]) -> Vec<bool> {
    let old: Vec<char> = block.editor_text.chars().collect();
    let new: Vec<char> = draft.chars().collect();
    let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let suffix = old.iter().rev().zip(new.iter().rev()).take(old.len().min(new.len()).saturating_sub(prefix)).take_while(|(a, b)| a == b).count();
    // The source character a draft character is, if the edit left it alone.
    let origin = |i: usize| {
        if i < prefix {
            Some(i)
        } else if i >= new.len().saturating_sub(suffix) {
            (old.len() + i).checked_sub(new.len())
        } else {
            None
        }
    };
    let mut source_rows = Vec::new();
    let mut start = 0;
    for (i, ch) in old.iter().enumerate() {
        if *ch == '\n' {
            source_rows.push(start..i);
            start = i + 1;
        }
    }
    source_rows.push(start..old.len());
    // A line break inside a source run would pair editor rows with the wrong visual rows.
    if source_rows.len() != block.rows.len() {
        return vec![false; rows.len()];
    }
    rows.iter()
        .enumerate()
        .map(|(r, range)| {
            source_rows.get(r).is_some_and(|source| {
                !range.is_empty() && range.len() == source.len() && range.clone().zip(source.clone()).all(|(i, j)| origin(i) == Some(j))
            })
        })
        .collect()
}

/// Rewrite visual rows while keeping the source style on each surviving character. Resource
/// names may differ between Unicode subsets of the same face; encoding searches those subsets.
pub(super) fn rewrite_styled_block(
    doc: &mut Document,
    page: usize,
    block: &TextBlock,
    lines: &[TextLine],
    text: Option<&str>,
    style: &BlockStyle,
) -> Result<LineEdit, EditError> {
    rewrite_styled_block_extra(doc, page, block, lines, text, style, &[], None)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rewrite_styled_block_extra(
    doc: &mut Document,
    page: usize,
    block: &TextBlock,
    lines: &[TextLine],
    text: Option<&str>,
    style: &BlockStyle,
    extras: &[Decoration],
    data: Option<&str>,
) -> Result<LineEdit, EditError> {
    let first = block.lines.first().and_then(|i| lines.get(*i)).ok_or_else(|| EditError::Invalid("the paragraph has no source runs".into()))?;
    let draft = match text {
        Some(t) if data.is_some() || t != block.text => t,
        _ => &block.editor_text,
    };
    if draft.len() > 4_000_000 {
        return Err(EditError::Invalid("the replacement text is too large".into()));
    }
    if draft == block.editor_text && style.is_unformatted() {
        return Ok(LineEdit { substituted: None });
    }
    let mut ranges: Vec<_> = style.ranges.iter().collect();
    ranges.sort_by_key(|r| r.range.start);
    if ranges.len() > 1024
        || ranges.iter().any(|r| {
            r.range.start >= r.range.end
                || draft.get(r.range.clone()).is_none()
                || [r.size, r.char_spacing, r.scale].iter().flatten().any(|n| !n.is_finite())
                || r.size.is_some_and(|n| n <= 0.0 || n > 14400.0)
                || r.color.is_some_and(|c| c.iter().any(|n| !n.is_finite() || !(0.0..=1.0).contains(n)))
        })
        || ranges.windows(2).any(|r| r[0].range.end > r[1].range.start)
    {
        return Err(EditError::Invalid("text style ranges must be disjoint UTF-8 boundaries with finite formatting (at most 1024 ranges)".into()));
    }
    let source_count = lines.len();
    let mut styled_lines = lines.to_vec();
    let mut styled_spans = Vec::new();
    let mut underlines = HashMap::new();
    let mut overrides = HashMap::new();
    for (span, source) in block.edited_spans(draft) {
        let mut edges = vec![span.start, span.end];
        for r in &ranges {
            for edge in [r.range.start, r.range.end] {
                if span.contains(&edge) {
                    edges.push(edge);
                }
            }
        }
        edges.sort_unstable();
        edges.dedup();
        for bounds in edges.windows(2) {
            let (Some(start), Some(end)) = (bounds.first().copied(), bounds.get(1).copied()) else { continue };
            let mut index = source;
            let selected = ranges.iter().find(|r| r.range.contains(&start)).copied();
            if selected.is_some() || style.family.is_some() || style.bold.is_some() {
                let default_range = RangeStyle {
                    range: start..end,
                    family: None,
                    resource: None,
                    size: None,
                    color: None,
                    underline: None,
                    char_spacing: None,
                    scale: None,
                };
                let r = selected.unwrap_or(&default_range);
                let mut line = lines.get(source).unwrap_or(first).clone();
                if let Some((family, bold, italic)) =
                    r.family.or(style.family).or_else(|| style.bold.map(|b| (source_family(&line.base_font), b, line.italic)))
                {
                    let base = family.base_font(bold, italic);
                    line.font = format!("PCRange{}", base.replace('-', ""));
                    line.base_font = base.to_owned();
                    line.bold = bold;
                    line.italic = italic;
                }
                if let Some(resource) = &r.resource {
                    line.font = resource.clone();
                }
                if let Some(size) = r.size {
                    line.size = size;
                }
                if let Some(color) = r.color {
                    line.color = color;
                    line.origin.state.fill = vec![Op::new("rg", color.map(Object::Real).to_vec())];
                }
                if let Some(spacing) = r.char_spacing {
                    line.origin.state.char_spacing = spacing / line.origin.k.max(1e-6);
                }
                if let Some(scale) = r.scale {
                    line.origin.state.scale = (scale / 100.0).clamp(0.1, 10.0);
                }
                index = styled_lines.len();
                styled_lines.push(line);
                if let Some(r) = selected {
                    overrides.insert(index, r);
                }
                if let Some(underline) = r.underline {
                    underlines.insert(index, underline);
                }
            }
            styled_spans.push((start..end, index));
        }
    }
    let lines = styled_lines.as_slice();
    let p = page_dict(doc, page)?;
    let mut res = p.dict.get(b"Resources").and_then(|r| doc.resolve(r).as_dict().cloned()).unwrap_or_default();
    let mut fonts = res.get(b"Font").and_then(|r| doc.resolve(r).as_dict().cloned()).unwrap_or_default();
    for line in lines.iter().filter(|line| line.font.starts_with("PCRange")) {
        let mut f = Dict::new();
        f.set(b"Type".to_vec(), Object::name("Font"));
        f.set(b"Subtype".to_vec(), Object::name("Type1"));
        f.set(b"BaseFont".to_vec(), Object::name(&line.base_font));
        f.set(b"Encoding".to_vec(), Object::name("WinAnsiEncoding"));
        fonts.set(line.font.as_bytes().to_vec(), Object::Dict(f));
    }
    let mut metrics = std::collections::BTreeMap::new();
    for (name, object) in fonts.iter().take(256) {
        if let Some(font) = doc.resolve(object).as_dict() {
            metrics.insert(String::from_utf8_lossy(name).into_owned(), Metrics::from_dict(doc, font));
        }
    }
    for index in &block.lines {
        if let Some(line) = lines.get(*index)
            && !metrics.contains_key(&line.font)
            && let Some(font) = fonts.get(line.font.as_bytes()).and_then(|f| doc.resolve(f).as_dict().cloned())
        {
            metrics.insert(line.font.clone(), Metrics::from_dict(doc, &font));
        }
    }
    if [style.size, style.line_spacing, style.char_spacing, style.scale, style.width].iter().flatten().any(|v| !v.is_finite())
        || style.color.is_some_and(|c| c.iter().any(|v| !v.is_finite()))
    {
        return Err(EditError::Invalid("the paragraph's formatting must use finite numbers".into()));
    }
    let [dx, dy] = style.offset.unwrap_or([0.0, 0.0]);
    if !dx.is_finite() || !dy.is_finite() || style.width.is_some_and(|w| !w.is_finite()) {
        return Err(EditError::Invalid("the paragraph's position and width must be finite".into()));
    }
    // A visual row grows even when it contains several source/font runs. Multi-row
    // paragraphs retain their container width; an explicit width always wins.
    let natural = if block.invisible || block.rows.len() == 1 {
        (p.crop(doc)[2] - 36.0 - (block.rect[0] + dx)).max(block.rect[2] - block.rect[0])
    } else {
        block.rect[2] - block.rect[0]
    };
    let width = style.width.unwrap_or(natural).clamp(1.0, 14_400.0);
    // A word inserted between a label and its body may inherit a subset
    // containing only the label's glyphs. Choose one native face for the
    // complete new word. Never change the resource for surviving characters.
    if data.is_none()
        && style.is_unformatted()
        && let Some(insert) = inserted_word(&block.editor_text, draft)
    {
        let word = &draft[insert.clone()];
        let covers = |index: usize| lines.get(index).and_then(|l| metrics.get(&l.font)).is_some_and(|m| source_encodes(m, word));
        if let Some((_, inherited)) = styled_spans.iter().find(|(r, index)| r.start < insert.end && insert.start < r.end && !covers(*index))
            && let Some(source) = lines.get(*inherited)
        {
            // Prefer a neighbour on this baseline. A repeated word can also
            // use its own subset from another run in the same paragraph.
            let candidate = styled_spans
                .iter()
                .filter_map(|(range, index)| {
                    let other = lines.get(*index)?;
                    let distance = insert.start.saturating_sub(range.end).max(range.start.saturating_sub(insert.end));
                    let adjacent = distance <= 1 && (source.origin.baseline - other.origin.baseline).abs() <= source.size * 0.25;
                    let repeated = other.text.split_whitespace().any(|w| w == word);
                    if !(adjacent || repeated) || !covers(*index) || !same_plane(source, other) || invisible(source) != invisible(other) {
                        return None;
                    }
                    Some((!adjacent, !repeated, distance, *index))
                })
                .min();
            if let Some((_, _, _, index)) = candidate {
                let mut adjusted = Vec::new();
                for (range, old) in styled_spans {
                    if range.end <= insert.start || range.start >= insert.end {
                        adjusted.push((range, old));
                        continue;
                    }
                    if range.start < insert.start {
                        adjusted.push((range.start..insert.start, old));
                    }
                    adjusted.push((range.start.max(insert.start)..range.end.min(insert.end), index));
                    if range.end > insert.end {
                        adjusted.push((insert.end..range.end, old));
                    }
                }
                styled_spans = adjusted;
            }
        }
    }
    // A symbolic font can decode a bullet without a reverse Unicode
    // mapping. Scope a single-row edit to that row, keeping other operators
    // native. Choose the inserted word's face before narrowing the scope.
    let mut isolated;
    let mut draft = draft;
    let mut block = block;
    let mut first = first;
    let mut width = width;
    let private = |c: char| ('\u{e000}'..='\u{f8ff}').contains(&c);
    if block.rows.len() > 1
        && data.is_none()
        && extras.is_empty()
        && style.is_unformatted()
        && block.lines.iter().all(|i| lines.get(*i).is_some_and(|l| l.scope.is_none()))
        && block.editor_text.chars().any(private)
    {
        let old: Vec<_> = block.editor_text.split('\n').collect();
        let new: Vec<_> = draft.split('\n').collect();
        let mut changed = old.iter().zip(&new).enumerate().filter(|(_, (a, b))| a != b);
        if old.len() == block.rows.len()
            && old.len() == new.len()
            && let Some((i, (before, after))) = changed.next()
            && changed.next().is_none()
            && !after.is_empty()
            && let Some(rect) = row_rect(&block.rows[i], lines)
            && let Some(anchor) = block.rows[i].first().and_then(|index| lines.get(*index))
            && !before.chars().any(private)
        {
            let start: usize = old[..i].iter().map(|s| s.len() + 1).sum();
            isolated = block.clone();
            isolated.rows = vec![block.rows[i].clone()];
            isolated.lines = block.rows[i].clone();
            isolated.rect = rect;
            isolated.text = before.to_string();
            isolated.editor_text = before.to_string();
            isolated.spans.clear();
            styled_spans = styled_spans
                .into_iter()
                .filter_map(|(r, index)| {
                    let left = r.start.max(start);
                    let right = r.end.min(start + after.len());
                    (left < right).then(|| (left - start..right - start, index))
                })
                .collect();
            first = anchor;
            block = &isolated;
            draft = after;
            width = (p.crop(doc)[2] - 36.0 - rect[0]).max(rect[2] - rect[0]).clamp(1.0, 14_400.0);
        }
    }
    // Each tuple is a character, its source style and an encodable resource name.
    let mut chars = Vec::new();
    // Planning can inspect fonts for rows that ultimately retain their
    // native operators. Report substitutions only for emitted glyphs.
    let mut substitutions = HashMap::new();
    let mut fallback_names: std::collections::BTreeMap<(String, char), String> = std::collections::BTreeMap::new();
    let mut full_faces: HashMap<String, String> = HashMap::new();
    let mut programs: HashMap<String, Option<std::sync::Arc<Vec<u8>>>> = HashMap::new();
    for (range, index) in styled_spans {
        let source = lines.get(index).unwrap_or(first);
        for ch in draft.get(range).unwrap_or_default().chars() {
            if ch == '\n' {
                chars.push((ch, index, source.font.clone()));
                continue;
            }
            let s = ch.to_string();
            let name = if let Some(resource) = overrides.get(&index).and_then(|r| r.resource.as_ref()).or(style.resource.as_ref()) {
                if !metrics.get(resource).is_some_and(|m| source_encodes(m, &s)) {
                    return Err(EditError::Invalid(format!("the selected font resource {resource} cannot show U+{:04X}", u32::from(ch))));
                }
                resource.clone()
            } else if metrics.get(&source.font).is_some_and(|m| ch == '\u{a0}' || source_encodes(m, &s)) {
                source.font.clone()
            } else if let Some((name, _)) = metrics.iter().find(|(_, m)| {
                pdfcraft_fonts::embedding::face_key(&m.base_font) == pdfcraft_fonts::embedding::face_key(&source.base_font) && source_encodes(m, &s)
            }) {
                name.clone()
            } else if let Some(face) =
                pdfcraft_fonts::embedding::matching_faces(&source.base_font).into_iter().find(|f| pdfcraft_fonts::embedding::covers(f.bytes, &s))
            {
                let key = face.name();
                if let Some(name) = full_faces.get(&key) {
                    name.clone()
                } else {
                    let name = pdfcraft_fonts::embedding::embed(doc, &mut fonts, face.bytes, face.family).map_err(EditError::Invalid)?;
                    let font = fonts
                        .get(name.as_bytes())
                        .and_then(|f| doc.dict(f))
                        .ok_or_else(|| EditError::Invalid("the full source font could not be loaded".into()))?;
                    metrics.insert(name.clone(), Metrics::from_dict(doc, &font));
                    full_faces.insert(key, name.clone());
                    name
                }
            } else if let Some(bytes) = programs
                .entry(source.font.clone())
                .or_insert_with(|| source_program(doc, &fonts, &source.font).map(std::sync::Arc::new))
                .clone()
                .filter(|bytes| pdfcraft_fonts::embedding::covers(bytes, &s))
            {
                // The document's own complete program of this font has the glyph: draw it with
                // that face rather than another family's fallback.
                let key = format!("source {}", source.font);
                if let Some(name) = full_faces.get(&key) {
                    name.clone()
                } else {
                    let family = pdfcraft_fonts::embedding::names(&bytes).map_or_else(|_| source.base_font.clone(), |(family, _)| family);
                    let name = pdfcraft_fonts::embedding::embed(doc, &mut fonts, &bytes, &family).map_err(EditError::Invalid)?;
                    let font = fonts
                        .get(name.as_bytes())
                        .and_then(|f| doc.dict(f))
                        .ok_or_else(|| EditError::Invalid("the source font could not be loaded".into()))?;
                    metrics.insert(name.clone(), Metrics::from_dict(doc, &font));
                    full_faces.insert(key, name.clone());
                    name
                }
            } else {
                let family = source_family(&source.base_font);
                if needs_type3(&s) {
                    let key = (source.base_font.rsplit('+').next().unwrap_or(&source.base_font).to_owned(), ch);
                    if let Some(name) = fallback_names.get(&key) {
                        chars.push((ch, index, name.clone()));
                        continue;
                    }
                    if fallback_names.len() >= MAX_TYPE3_GLYPHS {
                        return Err(EditError::Invalid("the replacement has too many fallback glyphs".into()));
                    }
                    let fallback = type3_font(doc, &mut fonts, &s, family, source.bold, MAX_TYPE3_GLYPHS)?;
                    let name = fallback.names.first().cloned().ok_or_else(no_japanese_font)?;
                    let dict = fonts
                        .get(name.as_bytes())
                        .and_then(|f| doc.resolve(f).as_dict().cloned())
                        .ok_or_else(|| EditError::Invalid("the fallback font could not be loaded".into()))?;
                    metrics.insert(name.clone(), Metrics::from_dict(doc, &dict));
                    substitutions.insert(name.clone(), fallback.family.to_string());
                    fallback_names.insert(key, name.clone());
                    name
                } else {
                    let base = family.base_font(source.bold, source.italic);
                    let name = format!("PCEd{}", base.replace('-', ""));
                    let mut f = Dict::new();
                    f.set(b"Type".to_vec(), Object::name("Font"));
                    f.set(b"Subtype".to_vec(), Object::name("Type1"));
                    f.set(b"BaseFont".to_vec(), Object::name(base));
                    f.set(b"Encoding".to_vec(), Object::name("WinAnsiEncoding"));
                    metrics.entry(name.clone()).or_insert_with(|| Metrics::from_dict(doc, &f));
                    fonts.set(name.clone().into_bytes(), Object::Dict(f));
                    substitutions.insert(name.clone(), base.to_string());
                    name
                }
            };
            chars.push((ch, index, name));
        }
    }
    let size_of = |source: &TextLine, index: usize| {
        overrides.get(&index).and_then(|r| r.size).or(style.size).unwrap_or(source.size).max(0.1) / source.origin.k.max(1e-6)
    };
    // A source run may carry TJ kerning/justification that is absent from its text state.
    // Keep its measured advance when rebuilding the run instead of making it wrap on entry.
    // Each font's space width, worked out once: when a font can't show a space, finding one
    // reads every font on the page, and doing that for every character of a paragraph made each
    // keystroke in a long paragraph take half a second (#2616).
    // Only for the fonts the paragraph uses, when first asked: working out every page font's width
    // up front would scan the page once per font for a short edit on a page of many fonts.
    let spaces: std::cell::RefCell<HashMap<String, f64>> = std::cell::RefCell::new(HashMap::new());
    let space_of = |name: &str, m: &Metrics, source: &TextLine| {
        if let Some(w) = spaces.borrow().get(name) {
            return *w;
        }
        let w = source_space(doc, &fonts, m, source);
        spaces.borrow_mut().insert(name.to_owned(), w);
        w
    };
    let mut calibration = HashMap::new();
    for (index, source) in lines.iter().enumerate() {
        if let Some(m) = metrics.get(&source.font) {
            let nominal = source_width(
                m,
                &source.text,
                source.origin.state.font.as_ref().map_or(1.0, |(_, s)| *s),
                space_of(&source.font, m, source),
                source.origin.state.char_spacing,
                source.origin.state.word_spacing,
            ) * source.origin.state.scale
                * across(source);
            let changed_face = style.resource.is_some() || overrides.get(&index).is_some_and(|r| r.family.is_some() || r.resource.is_some());
            let factor = if changed_face { 1.0 } else { run_calibration(source, nominal) };
            calibration.insert(index, factor);
        }
    }
    let advance = |item: &(char, usize, String)| -> f64 {
        let source = lines.get(item.1).unwrap_or(first);
        let Some(m) = metrics.get(&item.2) else { return 0.0 };
        source_width(
            m,
            &item.0.to_string(),
            size_of(source, item.1),
            space_of(&item.2, m, source),
            overrides
                .get(&item.1)
                .and_then(|r| r.char_spacing)
                .or(style.char_spacing)
                .map_or(source.origin.state.char_spacing, |c| c / source.origin.k.max(1e-6)),
            source.origin.state.word_spacing,
        ) * overrides.get(&item.1).and_then(|r| r.scale).or(style.scale).map_or(source.origin.state.scale, |s| (s / 100.0).clamp(0.1, 10.0))
            * across(source)
            * calibration.get(&item.1).copied().unwrap_or(1.0)
    };
    let measure = |items: &[(char, usize, String)]| -> Result<f64, EditError> {
        let mut width = 0.0;
        let mut at = 0;
        while let Some(item) = items.get(at) {
            let mut end = at + 1;
            while items.get(end).is_some_and(|v| v.1 == item.1 && v.2 == item.2) {
                end += 1;
            }
            let segment = items.get(at..end).unwrap_or_default();
            let string: String = segment.iter().map(|v| v.0).collect();
            if let Some((_, shaped, _)) = shape_source(doc, &fonts, &item.2, &string)? {
                let source = lines.get(item.1).unwrap_or(first);
                let scale =
                    overrides.get(&item.1).and_then(|r| r.scale).or(style.scale).map_or(source.origin.state.scale, |s| (s / 100.0).clamp(0.1, 10.0));
                let spacing = overrides
                    .get(&item.1)
                    .and_then(|r| r.char_spacing)
                    .or(style.char_spacing)
                    .map_or(source.origin.state.char_spacing, |s| s / source.origin.k.max(1e-6));
                width += (shaped.advance * size_of(source, item.1)
                    + spacing * string.chars().count() as f64
                    + source.origin.state.word_spacing * string.matches(' ').count() as f64)
                    * scale
                    * source.origin.k;
            } else {
                width += segment.iter().map(&advance).sum::<f64>();
            }
            at = end;
        }
        Ok(width)
    };
    let mut rows: Vec<Vec<(char, usize, String)>> = Vec::new();
    // Each row's characters, as indexes into the draft's characters (`chars` holds all of them).
    let mut row_ranges = Vec::new();
    let mut row_start = 0;
    let mut row = Vec::new();
    let mut row_width = 0.0;
    let plain = data.is_none() && extras.is_empty() && BlockStyle { fixed_rows: false, ranges: Vec::new(), ..style.clone() } == BlockStyle::default();
    let centre = (block.rect[0] + block.rect[2]) / 2.0;
    let lefts: Vec<_> = block.rows.iter().filter_map(|r| row_rect(r, lines).map(|r| r[0])).collect();
    let left_span = lefts.iter().copied().fold(f64::NEG_INFINITY, f64::max) - lefts.iter().copied().fold(f64::INFINITY, f64::min);
    // Inline layout anchors each unaligned row at its source left edge.
    // Re-inferring centering after typing would move the row on blur.
    let centered = !style.fixed_rows
        && block.rows.len() > 1
        && left_span > first.size * 0.5
        && block.rows.iter().all(|row| row_rect(row, lines).is_some_and(|r| ((r[0] + r[2]) / 2.0 - centre).abs() < first.size));
    // A centred row can use space on both sides. Retain the source
    // centre while possible, then clamp the row inside the column.
    // A row composed of separately anchored runs may have a fixed
    // marker. Its body must not expand backwards over that marker.
    // A significant asymmetric indent can also indicate a separate
    // ornament not present in the text layer. Keep its original gutter.
    let flexible_center = centered
        && block
            .rows
            .iter()
            .all(|row| row.len() == 1 && row_rect(row, lines).is_some_and(|r| ((r[0] + r[2]) / 2.0 - centre).abs() <= first.size * 0.25));
    let room_for = |left: f64| block.rect[2] - if flexible_center { block.rect[0] } else { left };
    // A small insertion can otherwise push the final word onto a new line,
    // moving every following baseline. Fit only the affected explicit row.
    // Prefer a natural line break to extra compression.
    let one_word = inserted_word(&block.editor_text, draft).is_some();
    let mut fits = HashMap::new();
    if plain
        && !style.fixed_rows
        && first.upright()
        && !block.invisible
        && draft != block.editor_text
        && !pdfcraft_fonts::source_shaping::required(draft)
        && draft.split('\n').count() == block.rows.len()
    {
        let original: Vec<_> = block.editor_text.split('\n').collect();
        let mut start = 0;
        let mut breaks = Vec::new();
        for (i, items) in chars.split(|v| v.0 == '\n').enumerate() {
            breaks.push(start..start + items.len());
            start += items.len() + 1;
            if i >= block.rows.len() {
                break;
            }
        }
        // Only move an inherited break within a continuous sentence. A new
        // hard return, a heading, or an indented list must stay independent.
        if original.len() == block.rows.len() && breaks.len() == original.len() {
            // Stage a chain of soft breaks. If a later row is a heading,
            // a new paragraph or has no room, roll back the entire chain.
            let mut pending = Vec::new();
            for i in 0..breaks.len().saturating_sub(1) {
                let upper = breaks[i].clone();
                let lower = breaks[i + 1].clone();
                let Some(a) = block.rows[i].first().and_then(|j| lines.get(*j)) else { continue };
                let Some(b) = block.rows[i + 1].first().and_then(|j| lines.get(*j)) else { continue };
                let continuation = |c: char| c.is_alphabetic() || matches!(c, ',' | ';');
                if upper.len() <= original[i].chars().count()
                    || upper.len() > 4096
                    || lower.is_empty()
                    || !chars[lower.clone()].iter().map(|t| t.0).eq(original[i + 1].chars())
                    || !chars[lower.start].0.is_lowercase()
                    || !original[i].ends_with(continuation)
                    || !continuation(chars[upper.end - 1].0)
                    || !original[i].chars().rev().take(3).eq(chars[upper.clone()].iter().rev().take(3).map(|v| v.0))
                    || !a.upright()
                    || !b.upright()
                    || a.font != b.font
                    || a.color != b.color
                    || (a.size - b.size).abs() > 0.1
                    || (!flexible_center && (a.rect[0] - b.rect[0]).abs() > a.size * 0.5)
                    || !(0.85..=1.6).contains(&((a.origin.baseline - b.origin.baseline) / a.size.max(0.1)))
                    || chars[upper.clone()].iter().any(|v| v.2 != a.font)
                {
                    if !pending.is_empty() {
                        break;
                    }
                    continue;
                }
                let room = room_for(a.rect[0]);
                let mut top = measure(&chars[upper.clone()])?;
                if top * 0.92 <= room {
                    if !pending.is_empty() {
                        pending.clear();
                        break;
                    }
                    continue;
                }
                let mut bottom = measure(&chars[lower.clone()])?;
                let mut cut = None;
                for j in (upper.start + 1..upper.end).rev() {
                    let step = advance(&chars[j]);
                    top -= step;
                    bottom += step;
                    let minimum = if j - upper.start > original[i].chars().count() { 0.92 } else { 1.0 };
                    if chars[j].0 == ' '
                        && top * minimum <= room
                        && continuation(chars[j - 1].0)
                        && chars.get(j + 1).is_some_and(|v| v.0.is_alphabetic())
                    {
                        cut = Some(j);
                        break;
                    }
                }
                let Some(j) = cut else { break };
                chars.swap(j, upper.end);
                pending.push((j, upper.end));
                if bottom * 0.92 <= room_for(b.rect[0]) {
                    pending.clear();
                    break;
                }
                breaks[i + 1].start = j + 1;
            }
            for (space, newline) in pending.into_iter().rev() {
                chars.swap(space, newline);
            }
        }
        let mut start = 0;
        for ((items, old), indices) in chars.split(|v| v.0 == '\n').zip(original).zip(&block.rows) {
            if !items.iter().map(|item| item.0).eq(old.chars())
                && let Some(rect) = row_rect(indices, lines)
            {
                let room = room_for(rect[0]);
                let needed = measure(items)?;
                // Replacing letters may increase width without adding characters.
                // Keep the original glyph aspect ratio for these corrections.

                let growing = items.len() > old.chars().count();
                let minimum = if growing { 0.92 } else { 1.0 };
                if growing && needed > room + 0.5 && room >= needed * minimum {
                    fits.insert(start, RowFit { measured: needed, scale: room / needed, tracking: 0.0, size_factor: 1.0 });
                } else if needed * minimum > room && needed > room + 0.5 && items.iter().all(|v| tracking_character(v.0)) {
                    // Express tracking as a fraction of each run's em. Its
                    // page advance also depends on the run's horizontal CTM.
                    let unit = items.iter().try_fold(0.0, |sum, v| {
                        let source = lines.get(v.1)?;
                        let m = metrics.get(&v.2)?;
                        if source.origin.state.char_spacing < -0.005 * size_of(source, v.1)
                            || source.is_list_marker()
                            || (!matches!(v.0, ' ' | '\u{a0}') && m.codes(&m.encode(&v.0.to_string())?).len() != 1)
                        {
                            return None;
                        }
                        Some(sum + size_of(source, v.1) * source.origin.state.scale * across(source) * calibration.get(&v.1).copied().unwrap_or(1.0))
                    });
                    if let Some(unit) = unit {
                        if let Some((scale, tracking)) = fit_tracking(needed, room, minimum, unit, one_word, rect[3] - rect[1]) {
                            fits.insert(start, RowFit { measured: needed, scale, tracking, size_factor: 1.0 });
                        } else if one_word
                            && growing
                            && style.is_unformatted()
                            && let Some(item) = items.first()
                            && let Some(source) = lines.get(item.1)
                            && items.iter().all(|v| {
                                let run = &lines[v.1];
                                run.font == v.2
                                    && run.origin.state.rise == 0.0
                                    && run.upright()
                                    && (run.size - source.size).abs() < 0.1
                                    && (run.origin.baseline - source.origin.baseline).abs() < 0.1
                            })
                            && let Some((scale, tracking, size_factor)) = compact_line(needed, room, unit, items.len(), source.size)
                        {
                            fits.insert(start, RowFit { measured: needed, scale, tracking, size_factor });
                        }
                    }
                }
            }
            start += items.len() + 1;
        }
    }
    // Wrap at word boundaries, retaining explicit source row breaks and whitespace.
    let mut at = 0;
    while at < chars.len() {
        let Some(item) = chars.get(at) else { break };
        if item.0 == '\n' {
            row_ranges.push(row_start..row_start + row.len());
            rows.push(std::mem::take(&mut row));
            row_width = 0.0;
            at += 1;
            row_start = at;
            continue;
        }
        let mut end = at + 1;
        if !item.0.is_whitespace() {
            // A word ends at a space, or where Chinese or Japanese text may break between characters.
            while let (Some(before), Some(c)) = (chars.get(end - 1), chars.get(end))
                && !c.0.is_whitespace()
                && !crate::linebreak::between(before.0, c.0)
            {
                end += 1;
            }
        }
        let word = chars.get(at..end).unwrap_or_default();
        let w = measure(word)?;
        // An indent alone is not a row. A long first word may overflow,
        // but must never shift the paragraph down by a blank line.
        if !item.0.is_whitespace()
            && !style.fixed_rows
            && row_width + w > fits.get(&row_start).map_or(width, |fit| fit.measured) + 0.5
            && row.iter().any(|c: &(char, usize, String)| !c.0.is_whitespace())
        {
            while row.last().is_some_and(|c: &(char, usize, String)| c.0.is_whitespace()) {
                row.pop();
            }
            row_ranges.push(row_start..row_start + row.len());
            rows.push(std::mem::take(&mut row));
            row_width = 0.0;
            row_start = at;
        }
        row.extend_from_slice(word);
        row_width += w;
        at = end;
    }
    if !row.is_empty() {
        row_ranges.push(row_start..row_start + row.len());
        rows.push(row);
    }
    let streams = content_streams(doc, &p.dict)?;
    let pieces = Pieces::join(&streams.iter().map(|(_, d)| d.as_slice()).collect::<Vec<_>>());
    let ops = pieces.parse().ops;
    // A row the edit doesn't reach keeps its source operators, so its kerning, TJ word gaps and
    // glyph widths stay exactly as they were instead of being rebuilt from the text state.
    let mut kept = if plain {
        untouched_rows(block, draft, &row_ranges).into_iter().zip(&rows).map(|(same, row)| same && row.iter().all(|c| c.1 < source_count)).collect()
    } else {
        vec![false; rows.len()]
    };
    // Appending needs one insertion point. Keep the earlier rows native
    // instead of falling back to rebuilding the entire paragraph.
    if plain
        && rows.len() > block.rows.len()
        && kept.iter().take(block.rows.len()).all(|k| *k)
        && let Some(last) = block.rows.iter().rposition(|r| !r.is_empty())
    {
        kept[last] = false;
    }
    let kept_lines: std::collections::HashSet<usize> =
        kept.iter().enumerate().filter(|(_, k)| **k).filter_map(|(r, _)| block.rows.get(r)).flatten().copied().collect();
    let rewritten: Vec<&TextLine> = block.lines.iter().filter(|i| !kept_lines.contains(i)).filter_map(|i| lines.get(*i)).collect();
    // The rewrite goes where the last rewritten row was drawn, after any backgrounds painted
    // between the rows. A dropped `'` or `"` also moved to the next line, which a kept row relies on.
    let lead =
        rewritten.last().copied().filter(|_| !rewritten.iter().flat_map(|l| &l.ops).any(|i| ops.get(*i).is_some_and(|op| op.is("'") || op.is("\""))));
    let (members, lead) = match lead {
        Some(lead) if !kept_lines.is_empty() => (rewritten, lead),
        _ => {
            kept.iter_mut().for_each(|k| *k = false);
            let all: Vec<&TextLine> = block.lines.iter().filter_map(|i| lines.get(*i)).collect();
            let last = all.last().copied().unwrap_or(first);
            (all, last)
        }
    };
    let substituted =
        rows.iter().zip(&kept).filter(|(_, keep)| !**keep).flat_map(|(row, _)| row).find_map(|item| substitutions.get(&item.2).cloned());
    let o = &lead.origin;
    for (row, _) in rows.iter().zip(&kept).filter(|(_, k)| !**k) {
        let text: String = row.iter().map(|v| v.0).collect();
        if pdfcraft_fonts::source_shaping::required(&text) && row.first().is_some_and(|first| row.iter().any(|v| v.1 != first.1 || v.2 != first.2)) {
            return Err(EditError::Invalid(
                "contextual/bidi text across font or style boundaries needs a uniform full-face row; mixed contextual runs are not yet supported"
                    .into(),
            ));
        }
    }
    let measured: Vec<_> = rows.iter().map(|r| measure(r)).collect::<Result<_, _>>()?;
    let mut shaped_runs = HashMap::new();
    let mut segment_advances = HashMap::new();
    for (row_index, row) in rows.iter().enumerate().filter(|(r, _)| !kept.get(*r).copied().unwrap_or(false)) {
        let mut at = 0;
        while let Some(item) = row.get(at) {
            let mut end = at + 1;
            while row.get(end).is_some_and(|v| v.1 == item.1 && v.2 == item.2) {
                end += 1;
            }
            segment_advances.insert((row_index, at), row.get(at..end).unwrap_or_default().iter().map(&advance).sum::<f64>());
            let string: String = row.get(at..end).unwrap_or_default().iter().map(|v| v.0).collect();
            if let Some((bytes, shaped, family)) = shape_source(doc, &fonts, &item.2, &string)? {
                shaped_runs.insert((row_index, at), (bytes, shaped, family));
            }
            at = end;
        }
    }
    let mut glyph_resources = HashMap::new();
    for (key, (bytes, shaped, family)) in &shaped_runs {
        let mappings: Vec<_> = shaped.glyphs.iter().map(|g| (g.text.clone(), g.id)).collect();
        let resource = pdfcraft_fonts::embedding::embed_mapping(doc, &mut fonts, bytes, family, &mappings).map_err(EditError::Invalid)?;
        glyph_resources.insert(*key, resource);
    }
    let n = pdfcraft_content::num;
    let mut block_ops = vec![Op::new("q", vec![])];
    if let Some(data) = data {
        let mut properties = Dict::new();
        properties.set(b"PNText".to_vec(), Object::String(PdfString::text(data)));
        block_ops.insert(0, Op::new("BDC", vec![Object::name("P"), Object::Dict(properties)]));
    }
    if first.editor_paragraph
        && let Some(scope) = first.scope
    {
        // The previous owned scope is removed below, including its cm operators.
        // Reapply its local transform so a later font/text edit cannot undo a move.
        let mut local = Matrix::IDENTITY;
        let mut stack = Vec::new();
        for op in ops.get(scope.saturating_add(1)..o.bt_op).unwrap_or_default() {
            if op.is("q") {
                if stack.len() >= 1024 {
                    return Err(EditError::Invalid("paragraph graphics state is too deeply nested".into()));
                }
                stack.push(local);
            } else if op.is("Q") {
                local = stack.pop().unwrap_or(Matrix::IDENTITY);
            } else if op.is("cm") {
                local = Matrix([
                    op.num(0).unwrap_or(1.),
                    op.num(1).unwrap_or(0.),
                    op.num(2).unwrap_or(0.),
                    op.num(3).unwrap_or(1.),
                    op.num(4).unwrap_or(0.),
                    op.num(5).unwrap_or(0.),
                ])
                .then(&local);
            }
        }
        if local.0.iter().any(|v| !v.is_finite()) {
            return Err(EditError::Invalid("invalid paragraph transform".into()));
        }
        block_ops.push(Op::new("cm", local.0.into_iter().map(n).collect()));
    }
    block_ops.extend(reveal_ops(block, lines, style, o.ctm)?);
    let back = Matrix([o.ctm[0], o.ctm[1], o.ctm[2], o.ctm[3], 0.0, 0.0])
        .invert()
        .ok_or_else(|| EditError::Invalid("the paragraph is drawn in a space it cannot be edited in".into()))?;
    let (tx, ty) = back.apply(dx, dy);
    block_ops.push(Op::new("cm", vec![n(1.0), n(0.0), n(0.0), n(1.0), n(tx), n(ty)]));
    // Inline formatting (including a fallback glyph) must not turn every original
    // baseline into fixed 1.5 spacing. Empty rows have no source anchor.
    // Widening a text frame leaves its original rows in place, including the
    // extra vertical separation used for headings and paragraph breaks.
    let preserve_frame_rows = style.fixed_rows
        && draft == block.editor_text
        && rows.len() == block.rows.len()
        && style.width.is_some_and(|w| w >= block.rect[2] - block.rect[0] - 0.1);
    let preserve_rows = style.line_spacing.is_none()
        && style.size.is_none()
        && (data.is_none()
            || preserve_frame_rows
            || (block.rows.len() > 1
                && rows.iter().all(|row| !row.is_empty())
                && style.ranges.iter().all(|r| r.size.is_none())
                && style.width.is_none_or(|w| (w - (block.rect[2] - block.rect[0])).abs() < 0.1)));
    let source_leading = if data.is_some() && !preserve_rows {
        rows.iter().flatten().filter_map(|item| lines.get(item.1).map(|line| size_of(line, item.1) * line.origin.k)).fold(0.1_f64, f64::max) * 1.5
    } else {
        block
            .rows
            .windows(2)
            .filter_map(|rows| {
                let a = rows[0].first().and_then(|i| lines.get(*i))?;
                let b = rows[1].first().and_then(|i| lines.get(*i))?;
                Some((a.origin.baseline - b.origin.baseline).abs())
            })
            .rfind(|v| *v > 0.0)
            .unwrap_or_else(|| first.wrap_leading())
    };
    let logical_baseline = |line: &TextLine| line.origin.baseline - if data.is_some() { line.origin.state.rise * line.origin.k } else { 0.0 };
    let list = block.lines.iter().any(|i| lines.get(*i).is_some_and(TextLine::is_list_marker));
    let mut baseline = logical_baseline(first);
    for (row_index, row) in rows.iter().enumerate() {
        let anchor = block.rows.get(row_index).and_then(|r| r.first()).and_then(|i| lines.get(*i));
        if preserve_rows && let Some(anchor) = anchor {
            baseline = logical_baseline(anchor);
        }
        let anchor = anchor.unwrap_or(first);
        if kept.get(row_index).copied().unwrap_or(false) {
            // Kept rows only occur without spacing or size changes, so this is the step below.
            baseline -= source_leading;
            continue;
        }
        let w = measured.get(row_index).copied().unwrap_or(0.0);
        let (fit, tighten, size_factor) = row_ranges
            .get(row_index)
            .and_then(|r| fits.get(&r.start))
            .filter(|fit| (w - fit.measured).abs() < 0.01)
            .map_or((1.0, 0.0, 1.0), |fit| (fit.scale, fit.tracking, fit.size_factor));
        let w = if tighten > 0.0 { room_for(block.rows.get(row_index).and_then(|r| row_rect(r, lines)).unwrap_or(block.rect)[0]) } else { w * fit };
        let align = style.align.unwrap_or(if centered { crate::added::Align::Center } else { crate::added::Align::Left });
        let original_rect = block
            .rows
            .get(row_index)
            .and_then(|row| row_rect(row, lines))
            .or_else(|| block.rows.last().and_then(|r| row_rect(r, lines)))
            .unwrap_or(block.rect);
        let original_width = style.width.is_none_or(|w| (w - (block.rect[2] - block.rect[0])).abs() < 0.1);
        let left = if style.fixed_rows && (original_width || preserve_frame_rows) && style.align.is_none() {
            block
                .rows
                .get(row_index)
                .or_else(|| block.rows.last())
                .and_then(|row| row.first())
                .and_then(|id| lines.get(*id))
                .map_or(original_rect[0], |line| line.origin.x)
        } else if (style.width.is_none() || list) && style.align.is_none() {
            original_rect[0]
        } else {
            block.rect[0]
        };
        let available = if style.width.is_none() && style.align.is_none() { original_rect[2] - original_rect[0] } else { width };
        let mut x = left
            + match align {
                crate::added::Align::Center => (available - w) / 2.0,
                crate::added::Align::Right => available - w,
                _ => 0.0,
            };
        if plain && flexible_center && style.align.is_none() && w <= block.rect[2] - block.rect[0] {
            x = x.max(block.rect[0]).min(block.rect[2] - w);
        }
        // A blank line paints no glyph. Keep its count on the following
        // text object without adding invisible characters to extracted text.
        if plain && !row.is_empty() {
            let blank = rows[..row_index].iter().rev().take_while(|r| r.is_empty()).count();
            if (1..=64).contains(&blank) && blank < row_index {
                let mut properties = Dict::new();
                properties.set(b"BlankRows".to_vec(), Object::Int(blank as i64));
                block_ops.push(Op::new("DP", vec![Object::name("PNContinuation"), Object::Dict(properties)]));
            }
        }
        let mut pos = 0;
        while pos < row.len() {
            let Some(item) = row.get(pos) else { break };
            let source = lines.get(item.1).unwrap_or(first);
            let mut end = pos + 1;
            while row.get(end).is_some_and(|other| other.1 == item.1 && other.2 == item.2) {
                end += 1;
            }
            let segment = row.get(pos..end).unwrap_or_default();
            let string: String = segment.iter().map(|c| c.0).collect();
            let m = metrics.get(&item.2).ok_or_else(|| EditError::Invalid("the paragraph font is missing".into()))?;
            if style.align.is_none() && pos > 0 && row.get(pos - 1).and_then(|v| lines.get(v.1)).is_some_and(TextLine::is_list_marker) {
                x = x.max(source.rect[0]);
            }
            let mut state = source.origin.state.clone();
            let emitted_size = size_of(source, item.1) * size_factor;
            state.font = Some((item.2.clone(), emitted_size));
            if let Some(c) = overrides.get(&item.1).and_then(|r| r.char_spacing).or(style.char_spacing) {
                state.char_spacing = c / source.origin.k.max(1e-6);
            }
            if let Some(s) = overrides.get(&item.1).and_then(|r| r.scale).or(style.scale) {
                state.scale = (s / 100.0).clamp(0.1, 10.0);
            }
            if !shaped_runs.contains_key(&(row_index, pos)) {
                state.char_spacing = state.char_spacing * size_factor - tighten * emitted_size;
                state.word_spacing *= size_factor;
                state.scale *= fit * calibration.get(&item.1).copied().unwrap_or(1.0);
            }
            if let Some([r, g, b]) = overrides.get(&item.1).and_then(|r| r.color).or(style.color) {
                state.fill = vec![Op::new("rg", vec![n(r), n(g), n(b)])];
            }
            let decoration = overrides.get(&item.1).and_then(|r| extras.iter().find(|e| e.range == r.range));
            if let Some(rise) = decoration.and_then(|e| e.rise) {
                state.rise = rise / source.origin.k.max(1e-6);
            }
            let inverse = Matrix(o.ctm).invert().ok_or_else(|| EditError::Invalid("the paragraph has a singular transform".into()))?;
            let mut tm = Matrix(source.origin.tm).then(&Matrix(source.origin.ctm)).then(&inverse).0;
            let (ax, ay) = back.apply(x - source.origin.x, baseline - logical_baseline(source));
            tm[4] += ax;
            tm[5] += ay;
            if let Some([r, g, b]) = decoration.and_then(|e| e.background) {
                let height = size_of(source, item.1) * source.origin.k;
                let advance = segment_advances.get(&(row_index, pos)).copied().unwrap_or(0.0);
                let (x0, y0) = back.apply(x - o.ctm[4], baseline - o.ctm[5] - height * 0.22);
                let (x1, y1) = back.apply(x + advance - o.ctm[4], baseline - o.ctm[5] + height * 0.85);
                block_ops.extend([
                    Op::new("q", vec![]),
                    Op::new("rg", vec![n(r), n(g), n(b)]),
                    Op::new("re", vec![n(x0), n(y0), n(x1 - x0), n(y1 - y0)]),
                    Op::new("f", vec![]),
                    Op::new("Q", vec![]),
                ]);
            }
            let mut segment_width = size_factor * fit * segment_advances.get(&(row_index, pos)).copied().unwrap_or(0.0)
                - tighten * segment.len() as f64 * emitted_size * state.scale * across(source);
            if let Some((_, shaped, _)) = shaped_runs.get(&(row_index, pos)) {
                let resource = glyph_resources.get(&(row_index, pos)).ok_or_else(|| EditError::Invalid("shaped font is missing".into()))?;
                let mut properties = Dict::new();
                properties.set(b"ActualText".to_vec(), Object::String(PdfString::text(&string)));
                block_ops.push(Op::new("BDC", vec![Object::name("Span"), Object::Dict(properties)]));
                state.font = Some((resource.clone(), size_of(source, item.1)));
                // Absolute glyph matrices preserve marks and contextual positions; font-program
                // codes are separate from Unicode and ToUnicode/ActualText keep logical text.
                let size = size_of(source, item.1);
                let mut extra = 0.0;
                for (i, glyph) in shaped.glyphs.iter().enumerate() {
                    let mut matrix = tm;
                    let x = (glyph.position[0] * size + extra) * state.scale;
                    let y = glyph.position[1] * size;
                    matrix[4] += matrix[0] * x + matrix[2] * y;
                    matrix[5] += matrix[1] * x + matrix[3] * y;
                    let code = u16::try_from(i + 1).map_err(|_| EditError::Invalid("shaped glyph limit".into()))?;
                    block_ops.push(Op::new("BT", vec![]));
                    block_ops.extend(state.ops());
                    block_ops.push(Op::new("Tm", matrix.map(n).to_vec()));
                    block_ops.push(Op::new("Tj", vec![Object::String(PdfString::literal(code.to_be_bytes().to_vec()))]));
                    block_ops.push(Op::new("ET", vec![]));
                    extra += state.char_spacing * glyph.text.chars().count() as f64 + state.word_spacing * glyph.text.matches(' ').count() as f64;
                }
                block_ops.push(Op::new("EMC", vec![]));
                segment_width = (shaped.advance * size + extra) * state.scale * source.origin.k;
            } else {
                block_ops.push(Op::new("BT", vec![]));
                block_ops.extend(state.ops());
                block_ops.push(Op::new("Tm", tm.iter().map(|v| n(*v)).collect()));
                if let Some(id) = first.moved_group {
                    block_ops.push(super::move_marker(id));
                }
                block_ops.extend(source_show(
                    m,
                    &string,
                    emitted_size,
                    spaces.borrow().get(&item.2).copied().unwrap_or_else(|| source_space(doc, &fonts, m, source)),
                    state.char_spacing,
                    state.word_spacing,
                )?);
                block_ops.push(Op::new("ET", vec![]));
            }
            if underlines.get(&item.1).copied().or(style.underline) == Some(true) {
                let [r, g, b] = overrides.get(&item.1).and_then(|r| r.color).or(style.color).unwrap_or(source.color);
                let underline_size = size_of(source, item.1) * source.origin.k;
                let (x0, y0) = back.apply(x - o.ctm[4], baseline - o.ctm[5] - underline_size * 0.12);
                let (x1, y1) = back.apply(x + segment_width - o.ctm[4], baseline - o.ctm[5] - underline_size * 0.12);
                block_ops.push(Op::new("RG", vec![n(r), n(g), n(b)]));
                block_ops.push(Op::new("w", vec![n(underline_size * 0.06 / o.ctm[2].hypot(o.ctm[3]).max(1e-6))]));
                block_ops.push(Op::new("m", vec![n(x0), n(y0)]));
                block_ops.push(Op::new("l", vec![n(x1), n(y1)]));
                block_ops.push(Op::new("S", vec![]));
            }
            if decoration.is_some_and(|e| e.strike) {
                let [r, g, b] = overrides.get(&item.1).and_then(|r| r.color).or(style.color).unwrap_or(source.color);
                let size = size_of(source, item.1) * source.origin.k;
                let (x0, y0) = back.apply(x - o.ctm[4], baseline - o.ctm[5] + size * 0.3);
                let (x1, y1) = back.apply(x + segment_width - o.ctm[4], baseline - o.ctm[5] + size * 0.3);
                block_ops.extend([
                    Op::new("RG", vec![n(r), n(g), n(b)]),
                    Op::new("w", vec![n(size * 0.06 / o.ctm[2].hypot(o.ctm[3]).max(1e-6))]),
                    Op::new("m", vec![n(x0), n(y0)]),
                    Op::new("l", vec![n(x1), n(y1)]),
                    Op::new("S", vec![]),
                ]);
            }
            x += segment_width;
            pos = end;
        }
        baseline -= if style.line_spacing.is_none() && style.size.is_none() {
            source_leading
        } else {
            style.line_spacing.unwrap_or(1.5).clamp(0.5, 5.0) * style.size.unwrap_or(anchor.size)
        };
    }
    block_ops.push(Op::new("Q", vec![]));
    if data.is_some() {
        block_ops.push(Op::new("EMC", vec![]));
    }
    let mut drop = coincident_ops(lines, &members);
    if let Some(scope) =
        first.scope.filter(|i| ops.get(*i).and_then(|o| o.operands.get(1)).and_then(Object::as_dict).is_some_and(|d| d.get(b"PNText").is_some()))
    {
        let mut depth = 0_usize;
        for (index, op) in ops.iter().enumerate().skip(scope) {
            if op.is("BMC") || op.is("BDC") {
                depth = depth.saturating_add(1);
            }
            if op.is("EMC") {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    drop.extend(scope..=index);
                    break;
                }
            }
        }
    }
    drop.extend(members.iter().flat_map(|l| l.ops.iter().copied()));
    let start = lead.ops.first().copied().unwrap_or(o.bt_op);
    let split = ops
        .get(o.bt_op..start)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .any(|(i, op)| matches!(op.op.as_slice(), b"Tj" | b"TJ" | b"'" | b"\"") && !drop.contains(&(o.bt_op + i)));
    let after = if split { &o.state } else { &o.bt_state };
    block_ops.extend(after.ops());
    if split {
        block_ops.insert(0, Op::new("ET", vec![]));
        block_ops.push(Op::new("BT", vec![]));
        block_ops.push(Op::new("Tm", o.tlm.iter().map(|v| n(*v)).collect()));
    }
    let at = if split { start } else { o.bt_op };
    let data = splice(&pieces, &ops, |i| (if i == at { std::mem::take(&mut block_ops) } else { Vec::new() }, !drop.contains(&i)));
    let contents = rewritten_contents(doc, &streams, data);
    res.set(b"Font".to_vec(), Object::Dict(fonts));
    doc.update_dict(p.obj, |d| {
        d.set(b"Contents".to_vec(), contents);
        d.set(b"Resources".to_vec(), Object::Dict(res));
    })?;
    Ok(LineEdit { substituted })
}

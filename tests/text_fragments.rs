use pdfcraft_cos::{Dict, Object, Stream};
use pdfnorris::document::Editor;

fn source(content: &[u8]) -> Editor {
    let mut doc = pdfcraft_create::blank(420., 595., 1).unwrap();
    let page = pdfcraft_model::pages(&doc)[0].obj;
    let mut font = Dict::new();
    font.set(b"Type".to_vec(), Object::name("Font"));
    font.set(b"Subtype".to_vec(), Object::name("Type1"));
    font.set(b"BaseFont".to_vec(), Object::name("Helvetica"));
    let mut fonts = Dict::new();
    fonts.set(b"F1".to_vec(), Object::Ref(doc.add(font)));
    let mut resources = Dict::new();
    resources.set(b"Font".to_vec(), Object::Dict(fonts));
    let content = doc.add(Stream::flate(Dict::new(), content));
    doc.update_dict(page, |d| {
        d.set(b"Resources".to_vec(), Object::Dict(resources));
        d.set(b"Contents".to_vec(), Object::Ref(content));
    })
    .unwrap();
    Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap()
}

#[test]
fn fragmented_native_paragraph_rejoins_interleaved_runs_and_edits_once() {
    let paragraph = b"BT /F1 12 Tf 1 0 0 1 50 500 Tm (Un texte ) Tj ET BT /F1 12 Tf 1 0 0 1 50 485 Tm (Suite du paragraphe.) Tj ET BT /F1 12 Tf 1 0 0 1 101 500 Tm (proche) Tj ET";
    for tagged in [false, true] {
        let mut content = Vec::new();
        if tagged {
            content.extend_from_slice(b"/P BMC ");
        }
        content.extend_from_slice(paragraph);
        if tagged {
            content.extend_from_slice(b" EMC ");
        }
        content.extend_from_slice(b" BT /F1 12 Tf 1 0 0 1 300 400 Tm (Voisin intact) Tj ET");
        let mut e = source(&content);
        let before = e.bytes.clone();
        let blocks = e.blocks(0).unwrap();
        assert_eq!(
            blocks.len(),
            2,
            "Fragments of the same paragraph must share a frame: {blocks:?}"
        );
        let index = blocks
            .iter()
            .position(|b| b.editor_text.contains("Un texte"))
            .unwrap();
        assert!(
            blocks[index]
                .editor_text
                .contains("proche\nSuite du paragraphe.")
        );
        e.rewrite(0, index, Some("Paragraphe corrige."), &Default::default())
            .unwrap();
        let text = e.text(0).unwrap().plain_text();
        assert!(text.contains("Paragraphe corrige."));
        assert!(text.contains("Voisin intact"));
        assert!(!text.contains("Suite du paragraphe"));
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
        e.redo().unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        assert!(
            reopened
                .text(0)
                .unwrap()
                .plain_text()
                .contains("Voisin intact")
        );
    }
}

#[test]
fn nearby_owned_frames_and_distant_columns_remain_independently_editable() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Colonne gauche) Tj ET BT /F1 12 Tf 250 500 Td (Colonne droite) Tj ET");
    assert_eq!(e.blocks(0).unwrap().len(), 2);
    for (id, text, rect) in [
        ("frame-a", "Premier cadre", [50., 330., 160., 350.]),
        ("frame-b", "Deuxieme cadre", [50., 315., 160., 335.]),
    ] {
        e.format_text(
            0,
            None,
            None,
            pdfnorris::rich::TextData {
                id: id.into(),
                text: text.into(),
                rect,
                base_size: 12.,
                base_color: [0.; 3],
                base_bold: false,
                base_italic: false,
                font_name: "Helvetica".into(),
                align: None,
                line_spacing: None,
                spans: vec![],
            },
            &[],
        )
        .unwrap();
    }
    let blocks = e.blocks(0).unwrap();
    let first = blocks
        .iter()
        .position(|b| b.editor_text == "Premier cadre")
        .unwrap();
    assert!(blocks.iter().any(|b| b.editor_text == "Deuxieme cadre"));
    e.rewrite(0, first, Some("Premier corrige"), &Default::default())
        .unwrap();
    let text = e.text(0).unwrap().plain_text();
    assert!(
        text.contains("Deuxieme cadre")
            && text.contains("Colonne droite")
            && text.contains("Colonne gauche")
    );
}

#[test]
fn same_advance_correction_preserves_native_kerning_and_other_rows() {
    let mut e = source(b"BT /F1 14 Tf 50 500 Td [(La) -100 ( page) 70 ( exacte)] TJ 0 -18 Td (Suite intacte) Tj ET");
    let before = e.bytes.clone();
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    let draft = original.replacen("La", "Le", 1);
    assert_ne!(original, draft);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let changed = e.bytes.clone();
    e.undo().unwrap();
    assert_eq!(e.bytes, before);
    e.redo().unwrap();
    assert_eq!(e.bytes, changed);
    let reopened = Editor::from_bytes(changed.as_ref().clone()).unwrap();
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
    let raw = content_of(&reopened);
    assert!(
        raw.contains("-100") && raw.contains("70") && raw.contains("TJ"),
        "{raw}"
    );
    assert!(raw.contains("0 -18 Td (Suite intacte) Tj ET"));
}

fn content_of(reopened: &Editor) -> String {
    let pages = pdfcraft_model::pages(&reopened.doc);
    let Object::Stream(stream) = reopened
        .doc
        .resolve(pages[0].dict.get(b"Contents").unwrap())
        .as_ref()
        .clone()
    else {
        panic!("expected one stream")
    };
    String::from_utf8(stream.decoded().unwrap()).unwrap()
}

#[test]
fn wider_letter_in_a_fragment_keeps_the_next_word_and_pen_in_place() {
    // In Helvetica, changing c into e adds 56 units. The following
    // space absorbs the difference before the independently painted suffix.
    let mut e = source(b"BT /F1 14 Tf 50 500 Td (Un ) Tj [(lac) -30 ( calme )] TJ (ici) Tj ET");
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    let draft = original.replacen("lac", "lae", 1);
    assert_ne!(original, draft);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
    let raw = content_of(&reopened);
    assert!(
        raw.contains("-30") && raw.contains("56") && raw.contains("(ici) Tj ET"),
        "{raw}"
    );
    assert!(raw.contains("(Un ) Tj"), "{raw}");
}

#[test]
fn changing_several_letters_keeps_adjacent_actual_text_and_original_kerning() {
    let mut e=source(b"BT /F1 14 Tf 50 500 Td /Span << /ActualText (fi) >> BDC (f) Tj (i) Tj EMC [(ne ) -12 (ab) 8 (ba) -20 ( ici)] TJ ET");
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    let draft = original.replacen("abba", "baab", 1);
    assert_ne!(original, draft);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
    let raw = content_of(&reopened);
    assert!(
        raw.contains("/ActualText (fi)") && raw.contains("(f) Tj (i) Tj EMC"),
        "{raw}"
    );
    assert!(
        raw.contains("-12") && raw.contains("-20") && raw.contains("8"),
        "{raw}"
    );
}

#[test]
fn compact_title_does_not_wrap_the_separately_positioned_colon() {
    let mut e=source(b"BT /F1 12 Tf 50 500 Td [(Exer) -2 (cice)] TJ ET BT /F1 12 Tf 96 500 Td ( :) Tj ET BT /F1 12 Tf 50 486 Td (Suite intacte) Tj ET");
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    let draft = original.replacen("Exercice", "Exerciee", 1);
    assert_ne!(original, draft);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
    let raw = content_of(&reopened);
    assert!(
        raw.contains("96 500 Td ( :) Tj ET") && raw.contains("50 486 Td (Suite intacte) Tj ET"),
        "{raw}"
    );
}

#[test]
fn successive_corrections_preserve_the_anchor_after_reopening_and_undo() {
    let mut e = source(b"BT /F1 14 Tf 50 500 Td [(Le ) -15 (lac calme )] TJ (ici) Tj 0 -18 Td (Suite intacte) Tj ET");
    let anchor = |e: &Editor| {
        let lines = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
        lines
            .into_iter()
            .map(|l| (l.base_font, l.rect))
            .collect::<Vec<_>>()
    };
    let initial = anchor(&e);
    for (from, to) in [("lac", "lae"), ("lae", "lac")].into_iter().cycle().take(6) {
        let before = e.bytes.clone();
        let original = e.blocks(0).unwrap()[0].editor_text.clone();
        let draft = original.replacen(from, to, 1);
        assert_ne!(original, draft);
        e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
        e.redo().unwrap();
        e = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        assert_eq!(e.blocks(0).unwrap()[0].editor_text, draft);
        let after = anchor(&e);
        assert_eq!(after.len(), initial.len());
        for ((face, rect), (old_face, old_rect)) in after.iter().zip(&initial) {
            assert_eq!(face, old_face);
            assert!(rect.iter().zip(old_rect).all(|(a, b)| (a - b).abs() < 0.01));
        }
    }
}

use pdfcraft_cos::{Dict, Object, Stream};
use pdfnorris::document::Editor;

fn source(content: &[u8]) -> Editor {
    source_with_spacing(content, false)
}

fn source_with_spacing(content: &[u8], positioned: bool) -> Editor {
    let mut doc = pdfcraft_create::blank(420., 595., 1).unwrap();
    let page = pdfcraft_model::pages(&doc)[0].obj;
    let mut font = Dict::new();
    font.set(b"Type".to_vec(), Object::name("Font"));
    font.set(b"Subtype".to_vec(), Object::name("Type1"));
    font.set(b"BaseFont".to_vec(), Object::name("Helvetica"));
    if positioned {
        font.set(b"FirstChar".to_vec(), Object::Int(32));
        font.set(b"LastChar".to_vec(), Object::Int(126));
        let mut widths = vec![Object::Int(500); 95];
        widths[0] = Object::Int(0);
        font.set(b"Widths".to_vec(), Object::Array(widths));
    }
    let mut fonts = Dict::new();
    fonts.set(b"F1".to_vec(), Object::Ref(doc.add(font)));
    if content.windows(3).any(|s| s == b"/F2") {
        let mut subset = Dict::new();
        subset.set(b"Type".to_vec(), Object::name("Font"));
        subset.set(b"Subtype".to_vec(), Object::name("Type1"));
        subset.set(b"BaseFont".to_vec(), Object::name("Helvetica-Bold"));
        let mut encoding = Dict::new();
        encoding.set(b"BaseEncoding".to_vec(), Object::name("WinAnsiEncoding"));
        encoding.set(
            b"Differences".to_vec(),
            Object::Array(vec![Object::Int(97), Object::name("zero")]),
        );
        subset.set(b"Encoding".to_vec(), Object::Dict(encoding));
        fonts.set(b"F2".to_vec(), Object::Ref(doc.add(subset)));
    }
    if content.windows(3).any(|s| s == b"/F3") {
        let mut symbol = Dict::new();
        symbol.set(b"Type".to_vec(), Object::name("Font"));
        symbol.set(b"Subtype".to_vec(), Object::name("Type1"));
        symbol.set(b"BaseFont".to_vec(), Object::name("Helvetica"));
        let cmap = b"begincmap 1 begincodespacerange <00> <FF> endcodespacerange 1 beginbfchar <58> <F0FE> endbfchar endcmap";
        let map = doc.add(Stream::flate(Dict::new(), cmap));
        symbol.set(b"ToUnicode".to_vec(), Object::Ref(map));
        fonts.set(b"F3".to_vec(), Object::Ref(doc.add(symbol)));
    }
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
fn explicit_weight_keeps_indent_and_repeated_spaces_after_reopen() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Une longue consigne a modifier ici) Tj ET");
    let before = e.bytes.clone();
    let style = pdfcraft_edit::BlockStyle {
        bold: Some(true),
        ..Default::default()
    };
    e.rewrite(0, 0, Some("  A   B"), &style).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, before);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(lines[0].text, "  A   B");
}

#[test]
fn indented_long_first_word_stays_on_the_source_baseline() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Court) Tj 0 -16 Td (Suite) Tj ET");
    let baseline = pdfcraft_edit::text_lines(&e.doc, 0).unwrap()[0].rect[1];
    let draft = "   Anticonstitutionnellement\nSuite";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    let first = lines
        .iter()
        .find(|l| l.text.contains("Anticonstitutionnellement"))
        .unwrap();
    assert!((first.rect[1] - baseline).abs() < 0.1);
}

#[test]
fn short_replacement_does_not_distort_glyphs_when_tracking_cannot_fit() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Lire ici le texte suivant) Tj ET");
    let before = e.blocks(0).unwrap().remove(0);
    let draft = before.editor_text.replace("ici", "aux");
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let after = reopened.blocks(0).unwrap().remove(0);
    assert_eq!(after.editor_text, draft);
    assert_eq!(after.base_font, before.base_font);
    assert_eq!(after.size, before.size);
    let natural = source(b"BT /F1 12 Tf 50 500 Td (Lire aux le texte suivant) Tj ET");
    assert!((after.rect[2] - natural.blocks(0).unwrap()[0].rect[2]).abs() < 0.1);
}

#[test]
fn replacing_narrow_letters_does_not_push_the_last_word_onto_the_next_row() {
    for tail in ["", " 0 -16 Td (Suite intacte) Tj"] {
        let mut e = source(
            format!(
                "BT /F1 12 Tf 50 500 Td (Lire ici le texte suivant avant de commencer) Tj{tail} ET"
            )
            .as_bytes(),
        );
        let before = e.blocks(0).unwrap()[0].clone();
        let draft = before.editor_text.replace("ici", "aux");
        let original = e.bytes.clone();
        e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, original);
        e.redo().unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let after = reopened.blocks(0).unwrap().remove(0);
        assert_eq!(after.editor_text, draft);
        assert!((after.rect[2] - before.rect[2]).abs() < 0.1);
        assert_eq!(after.rows.len(), before.rows.len());
    }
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
                resize_source: None,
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

#[test]
fn zero_width_spaces_keep_real_word_gaps_after_reopening() {
    let mut e = source_with_spacing(
        b"BT /F1 12 Tf 50 500 Td [(Dans) -225 (le) -226 (triangle) -227 (rectangle)] TJ ET",
        true,
    );
    let original = e.bytes.clone();
    let draft = "Dans le triangle bleu";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, original);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    let ink = &lines[0].ink;
    assert_eq!(ink.len(), 4);
    for pair in ink.windows(2) {
        let gap = pair[1][0] - pair[0][2];
        assert!((gap - 2.712).abs() < 0.05, "gap {gap}");
    }
}

#[test]
fn longer_edits_preserve_positioned_words_before_and_after_the_change() {
    let source_bytes =
        b"BT /F1 12 Tf 50 500 Td [(Da) 4 (ns) -221 (le) -240 (triangle) -227 (bleu)] TJ ET";
    for draft in [
        "Dans le petit triangle bleu",
        "Dans le triangle",
        "Dans le triangle bleu fonce",
        "Dans le cercle bleu",
    ] {
        let mut e = source_with_spacing(source_bytes, true);
        e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
        let raw = content_of(&reopened);
        assert!(
            raw.contains("-221") && raw.contains("-240") && raw.contains("(Da)"),
            "{raw}"
        );
    }
}

#[test]
fn overflow_is_allowed_and_preserves_the_next_question() {
    let mut e=source(b"BT /F1 12 Tf 50 500 Td (Une consigne assez longue) Tj ET BT /F1 12 Tf 72 481 Td (Suite) Tj ET");
    assert_eq!(e.blocks(0).unwrap().len(), 2);
    let before = e.bytes.clone();
    let draft = "Une consigne\nassez longue";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, before);
    e.redo().unwrap();
    let mut reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    let index = blocks
        .iter()
        .position(|b| b.editor_text == draft)
        .expect("editable overflow");
    assert!(blocks.iter().any(|b| b.editor_text == "Suite"));
    reopened
        .rewrite(
            0,
            index,
            None,
            &pdfcraft_edit::BlockStyle {
                offset: Some([0., 40.]),
                ..Default::default()
            },
        )
        .unwrap();
    let moved = reopened.blocks(0).unwrap();
    assert!(
        moved
            .iter()
            .any(|b| b.editor_text == "Suite" && (b.rect[0] - 72.).abs() < 0.01)
    );
    assert!(
        moved
            .iter()
            .any(|b| b.editor_text == draft
                && (b.rect[1] - blocks[index].rect[1] - 40.).abs() < 0.05)
    );

    let index = moved.iter().position(|b| b.editor_text == draft).unwrap();
    reopened
        .rewrite(
            0,
            index,
            Some(draft),
            &pdfcraft_edit::BlockStyle {
                width: Some(240.),
                ..Default::default()
            },
        )
        .unwrap();
    let resized = reopened.blocks(0).unwrap();
    assert!(
        resized
            .iter()
            .any(|b| b.editor_text == draft && (b.rect[2] - b.rect[0] - 240.).abs() < 0.05)
    );
    assert!(resized.iter().any(|b| b.editor_text == "Suite"));
}

#[test]
fn inserting_a_word_in_a_short_row_keeps_the_next_row_and_its_kerning() {
    let mut e = source_with_spacing(b"BT /F1 12 Tf 50 500 Td [(Da) 4 (ns) -221 (le) -240 (triangle)] TJ 0 -16 Td [(Une) -223 (autre) -228 (ligne) -216 (plus) -221 (longue)] TJ ET",true);
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    assert!(original.contains("\nUne autre"));
    let draft = original.replace("le triangle", "le petit triangle");
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let raw = content_of(&reopened);
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
    assert!(
        raw.contains("(Da)")
            && raw.contains("-240")
            && raw.contains(
                "0 -16 Td [(Une) -223 (autre) -228 (ligne) -216 (plus) -221 (longue)] TJ ET"
            ),
        "{raw}"
    );
}

#[test]
fn short_insertion_fits_without_changing_the_following_baseline() {
    for tail in ["", " 0 -16 Td (Suite intacte) Tj"] {
        let mut e = source(format!("BT /F1 12 Tf 50 500 Td (Une consigne assez longue pour tenir en une ligne) Tj{tail} ET").as_bytes());
        let initial = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
        let original = e.bytes.clone();
        let draft = e.blocks(0).unwrap()[0]
            .editor_text
            .replacen("Une ", "Une si ", 1);
        e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, original);
        e.redo().unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
        let after = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
        assert_eq!(after.len(), initial.len());
        for before in initial {
            let line = after
                .iter()
                .find(|line| (line.rect[1] - before.rect[1]).abs() < 0.01)
                .unwrap();
            assert_eq!(before.base_font, line.base_font);
            assert!(
                line.rect
                    .iter()
                    .zip(before.rect)
                    .all(|(a, b)| (a - b).abs() < 0.05),
                "{:?} {:?}",
                line.rect,
                before.rect
            );
        }
    }
}

#[test]
fn long_insertions_and_explicit_scales_keep_their_width() {
    let line = b"BT /F1 12 Tf 50 500 Td (Une courte ligne) Tj ET";
    for (draft, scale) in [
        ("Une bien plus longue ligne", None),
        ("Une courte ligne.", Some(100.0)),
    ] {
        let mut e = source(line);
        let style = pdfcraft_edit::BlockStyle {
            scale,
            ..Default::default()
        };
        e.rewrite(0, 0, Some(draft), &style).unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let expected = source(format!("BT /F1 12 Tf 50 500 Td ({draft}) Tj ET").as_bytes());
        let rect = |e: &Editor| e.blocks(0).unwrap()[0].rect;
        assert_eq!(rect(&reopened), rect(&expected));
    }
}

#[test]
fn reflow_moves_only_a_whole_word_onto_a_continuation() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Nous calculons la longueur du triangle) Tj 0 -15 Td (rectangle ici) Tj ET");
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    assert!(original.contains("triangle\nrectangle"), "{original}");
    let draft = original.replace("calculons", "calculons aussi");
    let before = e.bytes.clone();
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, before);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    assert_eq!(
        blocks[0].editor_text,
        "Nous calculons aussi la longueur du\ntriangle rectangle ici"
    );
    assert!((blocks[0].rect[1] - 482.0).abs() < 0.05);
}

#[test]
fn inserted_word_uses_body_font_when_label_cannot_encode_it() {
    let mut e = source(
        b"BT /F2 12 Tf 50 500 Td (1. ) Tj /F1 12 Tf (Calculer la longueur du triangle) Tj ET",
    );
    let original = e.bytes.clone();
    let draft = "1. la Calculer la longueur du triangle";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, original);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
}

#[test]
fn edit_keeps_private_symbol_on_the_following_row() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Calculer le prix) Tj 0 -15 Td /F3 12 Tf (X) Tj /F1 12 Tf ( Choisir la bonne case) Tj ET");
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    assert!(original.contains("\n\u{f0fe}"), "{original:?}");
    let draft = original.replace("le prix", "le nouveau prix");
    let before = e.bytes.clone();
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, before);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let text = reopened
        .blocks(0)
        .unwrap()
        .into_iter()
        .map(|b| b.editor_text)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(text, draft);
}

#[test]
fn vertical_mixed_fonts_keep_their_axis_after_insertion() {
    for matrix in ["0 1 -1 0 120 100", "0 -1 1 0 120 500"] {
        let mut e = source(format!("BT /F2 12 Tf {matrix} Tm (1. ) Tj /F1 12 Tf (Calculer la longueur du triangle) Tj ET").as_bytes());
        let before = e.bytes.clone();
        let initial = &e.blocks(0).unwrap()[0];
        let angle = initial.rotation;
        assert!((angle.abs() - 90.0).abs() < 0.01);
        let draft = "1. la Calculer la longueur du triangle";
        e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
        e.redo().unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let block = &reopened.blocks(0).unwrap()[0];
        assert_eq!(block.editor_text, draft);
        assert!((block.rotation - angle).abs() < 0.01);
        assert!((block.rect[0] - initial.rect[0]).abs() < 0.1);
        assert!(block.lines.len() >= 2);
    }
}

#[test]
fn centered_continuation_can_expand_on_both_sides() {
    // At 12 pt the first row is about 93 pt wide and the second 129 pt.
    let mut e =
        source(b"BT /F1 12 Tf 68 500 Td (Mesure de masse) Tj -18 -15 Td (CALCULER LA MASSE) Tj ET");
    let before = e.blocks(0).unwrap()[0].clone();
    assert_eq!(before.rows.len(), 2);
    let draft = before.editor_text.replacen("de ", "de solide ", 1);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let block = &reopened.blocks(0).unwrap()[0];
    assert_eq!(block.editor_text, draft);
    assert!(block.rect[0] >= before.rect[0] - 0.1);
    assert!(block.rect[2] <= before.rect[2] + 0.1);
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    let first = &lines[block.rows[0][0]];
    assert!(first.rect[0] < 60.);
    assert!((first.size - 12.).abs() < 0.01);
}

#[test]
fn asymmetric_indent_does_not_spend_the_marker_gutter() {
    let mut e =
        source(b"BT /F1 12 Tf 74 500 Td (Mesure de masse) Tj -24 -15 Td (CALCULER LA MASSE) Tj ET");
    let before = e.blocks(0).unwrap()[0].clone();
    assert_eq!(before.rows.len(), 2);
    let lines = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
    let left = lines[before.rows[0][0]].rect[0];
    let room = before.rect[2] - left;
    let draft = before.editor_text.replacen("de ", "de fin ", 1);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let block = &reopened.blocks(0).unwrap()[0];
    assert_eq!(block.editor_text, draft);
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    let rect = lines[block.rows[0][0]].rect;
    assert!(rect[2] - rect[0] <= room + 0.1, "{rect:?} {room}");
}

#[test]
fn display_title_insertion_keeps_native_height_and_second_baseline() {
    let mut e = source(
        b"BT /F1 24 Tf 35 500 Td (Calculer la longueur) Tj 20 -30 Td (Exercice suivant) Tj ET",
    );
    let original = e.bytes.clone();
    let before = e.blocks(0).unwrap()[0].clone();
    assert_eq!(before.rows.len(), 2);
    let draft = before.editor_text.replacen("la ", "la plus ", 1);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, original);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let block = &reopened.blocks(0).unwrap()[0];
    assert_eq!(block.editor_text, draft);
    assert_eq!(block.rows.len(), 2);
    for (a, b) in block.rect.iter().zip(before.rect) {
        assert!((a - b).abs() < 0.1, "{:?} {:?}", block.rect, before.rect);
    }
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert!((lines[block.rows[0][0]].size - 24.).abs() < 0.01);
}

#[test]
fn closing_spaces_still_separate_independent_text_after_reopen() {
    let mut e = source(b"BT /F1 14 Tf 50 500 Td (Voir le triangle  ) Tj ET");
    let draft = "Voir ici le triangle  ";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let runs = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(runs[0].text, draft);
}

#[test]
fn body_insertion_trades_width_for_height_without_passing_the_size_floor() {
    let mut e = source(b"BT /F1 12 Tf 36 500 Td (Soleil levant) Tj ET");
    let right = e.blocks(0).unwrap()[0].rect[2];
    let draft = "Soleil ami levant";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let block = &reopened.blocks(0).unwrap()[0];
    assert_eq!(block.editor_text, draft);
    assert_eq!(block.lines.len(), 1);
    let line = &pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap()[block.lines[0]];
    assert!(line.size >= 11.039 && line.size <= 12.0, "{}", line.size);
    assert!(block.rect[2] <= right + 0.1, "{right} {:?}", block.rect);
}

#[test]
fn rounded_heading_and_native_spacing_survive_insertion() {
    for (points, spacing) in [
        ("17.999", ""),
        ("22", "0.011 Tw -0.02 Tc"),
        ("22", "-0.004 Tw"),
    ] {
        let mut e = source(
            format!("BT /F1 {points} Tf {spacing} 36 500 Td (Soleil levant) Tj ET").as_bytes(),
        );
        let before = e.bytes.clone();
        let initial = e.blocks(0).unwrap()[0].clone();
        let draft = "Soleil matin levant";
        e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
        e.redo().unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let block = &reopened.blocks(0).unwrap()[0];
        assert_eq!(block.editor_text, draft);
        assert!(
            block.rect[2] <= initial.rect[2] + 0.1,
            "{points} {spacing} {:?}",
            block.rect
        );
        assert_eq!(block.lines.len(), initial.lines.len());
    }
}

#[test]
fn compact_title_fits_one_or_two_runs_and_preserves_colour() {
    for content in [
        "BT /F1 22 Tf 36 500 Td (Soleil levant) Tj ET",
        "BT /F1 22 Tf 36 500 Td (Soleil ) Tj 1 0 0 rg (levant) Tj ET",
    ] {
        let mut e = source(content.as_bytes());
        let before = e.bytes.clone();
        let initial = e.blocks(0).unwrap()[0].clone();
        let lines = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
        let last = &lines[*initial.lines.last().unwrap()];
        let draft = "Soleil matin levant";
        e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
        e.redo().unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let block = &reopened.blocks(0).unwrap()[0];
        assert_eq!(block.editor_text, draft);
        assert!(
            block.rect[2] <= initial.rect[2] + 0.1,
            "{:?} {:?}",
            initial.rect,
            block.rect
        );
        let after = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
        let tail = &after[*block.lines.last().unwrap()];
        assert_eq!(tail.color, last.color);
        assert_eq!(tail.base_font, last.base_font);
        assert!((17.59..22.0).contains(&tail.size));
    }
}

#[test]
fn small_body_type_never_shrinks_below_ten_points() {
    for size in [9., 10., 12.] {
        let mut e =
            source(format!("BT /F1 {size} Tf 36 500 Td (Calculer la longueur) Tj ET").as_bytes());
        let draft = "Calculer la plus longueur";
        e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
        let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
        assert_eq!(reopened.blocks(0).unwrap()[0].editor_text, draft);
        assert!(lines[0].size >= f64::min(size, 10.0) - 0.01);
        assert!(lines[0].size >= size * 0.92 - 0.01);
    }
}

#[test]
fn oversized_display_word_keeps_the_next_baseline_and_original_face() {
    let mut e = source(b"BT /F1 36 Tf 36 500 Td (Soleil levant) Tj 0 -43 Td (Exercice) Tj ET");
    let before = e.bytes.clone();
    let original = e.blocks(0).unwrap()[0].clone();
    assert_eq!(original.rows.len(), 2);
    let initial = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
    let draft = original.editor_text.replacen("Soleil ", "Soleil matin ", 1);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    e.undo().unwrap();
    assert_eq!(e.bytes, before);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    let text = blocks
        .iter()
        .map(|b| b.editor_text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(text, draft);
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(lines.len(), initial.len());
    let title = lines.iter().find(|l| l.text.starts_with("Soleil")).unwrap();
    assert_eq!(title.base_font, initial[original.rows[0][0]].base_font);
    assert!((28.79..36.0).contains(&title.size), "{}", title.size);
    assert!(title.rect[2] <= original.rect[2] + 0.1);
    let next = lines.iter().find(|l| l.text == "Exercice").unwrap();
    assert_eq!(next.rect, initial[original.rows[1][0]].rect);
}

#[test]
fn continuous_paragraph_can_carry_words_across_two_breaks() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Nous calculons la longueur du triangle) Tj 0 -15 Td (rectangle puis la distance entre deux) Tj 0 -15 Td (points ici) Tj ET");
    let original = e.blocks(0).unwrap()[0].editor_text.clone();
    assert_eq!(original.lines().count(), 3);
    let draft = original.replace("calculons", "calculons aussi");
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    let text = &blocks[0].editor_text;
    assert_eq!(text.lines().count(), 3, "{text}");
    assert!(text.contains("\ntriangle rectangle"), "{text}");
    assert!(text.contains("deux points ici"), "{text}");
    assert!(text.split_whitespace().eq(draft.split_whitespace()));
}

#[test]
fn tracking_with_two_runs_preserves_the_right_edge() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Une ) Tj 1 0 0 rg (consigne assez longue) Tj ET");
    let block = &e.blocks(0).unwrap()[0];
    assert!(block.lines.len() > 1);
    let width = block.rect[2];
    let draft = "Une si consigne assez longue";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    assert_eq!(blocks[0].editor_text, draft);
    assert!((blocks[0].rect[2] - width).abs() < 0.1);
}

#[test]
fn tracking_compensation_keeps_letters_and_the_original_width() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Une consigne assez longue) Tj ET");
    let width = e.blocks(0).unwrap()[0].rect[2];
    let draft = "Une si consigne assez longue";
    e.rewrite(0, 0, Some(draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    assert_eq!(blocks[0].editor_text, draft);
    assert!(
        (blocks[0].rect[2] - width).abs() < 0.05,
        "{} {width}",
        blocks[0].rect[2]
    );
}

#[test]
fn reflow_does_not_absorb_a_separate_heading() {
    let mut e = source(b"BT /F1 12 Tf 50 500 Td (Nous calculons la longueur du triangle) Tj 0 -15 Td (Exercice suivant) Tj ET");
    let draft = e.blocks(0).unwrap()[0]
        .editor_text
        .replace("calculons", "calculons aussi");
    assert!(draft.ends_with("\nExercice suivant"));
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    assert!(
        reopened
            .blocks(0)
            .unwrap()
            .iter()
            .any(|b| b.editor_text.lines().any(|l| l == "Exercice suivant"))
    );
}

#[test]
fn actual_text_boundaries_survive_repeated_moves_and_reopening() {
    for content in [
        &b"/Span << /ActualText (fine) >> BDC BT /F1 14 Tf 50 500 Td (fi) Tj (ne) Tj ET EMC"[..],
        &b"BT /F1 14 Tf 50 500 Td /Span << /ActualText (fine) >> BDC (fi) Tj (ne) Tj EMC ET"[..],
    ] {
        let mut bytes = content.to_vec();
        bytes.extend_from_slice(b" BT /F1 14 Tf 50 300 Td (Autre) Tj ET");
        let mut e = source(&bytes);
        let initial = e.blocks(0).unwrap();
        let original = initial
            .iter()
            .find(|b| b.editor_text == "fine")
            .unwrap()
            .rect;
        let other = initial
            .iter()
            .find(|b| b.editor_text == "Autre")
            .unwrap()
            .rect;
        for step in 1..=2 {
            let index = e
                .blocks(0)
                .unwrap()
                .iter()
                .position(|b| b.editor_text == "fine")
                .unwrap();
            let before = e.bytes.clone();
            e.move_block(0, index, [21., 32.]).unwrap();
            e.undo().unwrap();
            assert_eq!(e.bytes, before);
            e.redo().unwrap();
            e = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
            let blocks = e.blocks(0).unwrap();
            assert_eq!(blocks.len(), 2);
            let rect = blocks
                .iter()
                .find(|b| b.editor_text == "fine")
                .unwrap()
                .rect;
            for i in 0..4 {
                assert!((rect[i] - original[i] - f64::from(step) * [21., 32.][i % 2]).abs() < 0.01);
            }
            assert_eq!(
                blocks
                    .iter()
                    .find(|b| b.editor_text == "Autre")
                    .unwrap()
                    .rect,
                other
            );
            let raw = content_of(&e);
            for item in ["/ActualText (fine)", "BDC", "EMC", "(fi) Tj", "(ne) Tj"] {
                assert_eq!(raw.matches(item).count(), 1);
            }
        }
    }
}

#[test]
fn actual_text_wrapping_a_text_object_allows_group_resize() {
    let mut e =
        source(b"/Span << /ActualText (fine) >> BDC BT /F1 14 Tf 50 500 Td (fi) Tj (ne) Tj ET EMC");
    let targets: Vec<_> = e
        .selection_items(0)
        .unwrap()
        .iter()
        .map(|item| item.target)
        .collect();
    e.resize_selection(0, &targets, [0., 0., 420., 595.], [0., 0., 210., 297.5])
        .unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    assert_eq!(blocks[0].editor_text, "fine");
    assert!((blocks[0].rect[0] - 25.).abs() < 0.01);
    assert_eq!(
        content_of(&reopened).matches("/ActualText (fine)").count(),
        1
    );
}

#[test]
fn blank_rows_stay_with_the_edited_paragraph_after_move_and_reopen() {
    let mut e =
        source(b"BT /F1 12 Tf 50 500 Td (Une premiere ligne) Tj 0 -15 Td (Deuxieme ligne) Tj ET");
    let draft = format!("{}\n\n\nSuite", e.blocks(0).unwrap()[0].editor_text);
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let before = e.blocks(0).unwrap();
    assert_eq!(before[0].editor_text, draft);
    e.move_block(0, 0, [22., 44.]).unwrap();
    e.undo().unwrap();
    assert_eq!(e.blocks(0).unwrap()[0].rect, before[0].rect);
    e.redo().unwrap();
    let reopened = Editor::from_bytes((*e.bytes).clone()).unwrap();
    let bs = reopened.blocks(0).unwrap();
    assert_eq!(bs.len(), 1);
    assert_eq!(bs[0].editor_text, draft);
    assert_eq!(bs[0].rows.len(), 5);
    for (i, d) in [22., 44., 22., 44.].iter().enumerate() {
        assert!((bs[0].rect[i] - before[0].rect[i] - d).abs() < 0.01);
    }
}

#[test]
fn bullet_body_retains_its_indent_and_wrapped_line_after_edit() {
    let mut e=source(b"BT /F1 12 Tf 50 500 Td (\\267) Tj ET BT /F1 12 Tf 68 500 Td (Le nombre choisi) Tj 0 -15 Td (est positif.) Tj ET");
    let bs = e.blocks(0).unwrap();
    assert_eq!(
        bs.len(),
        1,
        "{:?}",
        bs.iter().map(|b| &b.editor_text).collect::<Vec<_>>()
    );
    let draft = bs[0].editor_text.replace("choisi", "entier");
    e.rewrite(0, 0, Some(&draft), &Default::default()).unwrap();
    let reopened = Editor::from_bytes((*e.bytes).clone()).unwrap();
    let bs = reopened.blocks(0).unwrap();
    assert_eq!(bs[0].editor_text, draft);
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(bs[0].rows.len(), 2);
    assert!(lines[bs[0].rows[0][0]].is_list_marker());
    for row in &bs[0].rows {
        assert!((lines[*row.last().unwrap()].rect[0] - 68.).abs() < 0.01);
    }
}

#[test]
fn underline_moves_twice_without_a_rule_or_the_next_paragraph() {
    let mut e = source(
        b"BT /F1 12 Tf 50 500 Td (Test) Tj ET
        q 1 0 0 1 50 499 cm 0.6 w 0 0 m 23.34 0 l S Q
        0.6 w 50 490 m 280 490 l S
        BT /F1 12 Tf 50 450 Td (Other paragraph) Tj ET",
    );
    for delta in [[0., -35.], [20., -100.]] {
        e.move_block(0, 0, delta).unwrap();
        e = Editor::from_bytes((*e.bytes).clone()).unwrap();
        let bs = e.blocks(0).unwrap();
        assert_eq!(bs.len(), 2);
        let lines = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
        let (segment, _) = lines[0].underline_segment().unwrap();
        assert!((segment[0] - lines[0].rect[0]).abs() < 0.01);
        assert!((segment[1] - lines[0].baseline()[1] + 1.).abs() < 0.01);
        assert_eq!(lines[1].baseline(), [50., 450.]);
        assert!(
            e.drawings(0)
                .unwrap()
                .iter()
                .any(|d| d.drawing.a == [50., 490.])
        );
    }
}
#[test]
fn dashed_or_multisegment_strokes_never_become_underlines() {
    let e = source(
        b"BT /F1 12 Tf 50 500 Td (Test) Tj ET
        q [2 3] 0 d 0.6 w 50 499 m 73.34 499 l S Q
        50 499 m 73.34 499 l 73.34 470 l S",
    );
    assert!(
        pdfcraft_edit::text_lines(&e.doc, 0).unwrap()[0]
            .underline_segment()
            .is_none()
    );
}

#[test]
fn fixed_rows_keep_the_preview_origin_even_when_source_looks_centered() {
    let mut e =
        source(b"BT /F1 12 Tf 68 500 Td (Mesure de masse) Tj -18 -15 Td (CALCULER LA MASSE) Tj ET");
    let draft = e.blocks(0).unwrap()[0]
        .editor_text
        .replacen("de ", "de solide ", 1);
    let style = pdfcraft_edit::BlockStyle {
        fixed_rows: true,
        ..Default::default()
    };
    e.rewrite(0, 0, Some(&draft), &style).unwrap();
    let reopened = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    let first = lines.iter().find(|l| l.text.contains("Mesure")).unwrap();
    assert!(
        (first.baseline()[0] - 68.).abs() < 0.01,
        "{:?}",
        first.baseline()
    );
}

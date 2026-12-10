use pdfnorris::document::Editor;

#[test]
fn corrected_instruction_can_be_reopened_without_changing_the_original() {
    let directory = tempfile::tempdir().unwrap();
    let original = directory.path().join("Épreuve de fractions.pdf");
    let copy = directory.path().join("Épreuve de fractions corrigée.pdf");
    let instruction = "Calculer la somme des deux fractions.";
    let corrected = "Calculer la différence des deux fractions.";
    let fixture = pdfcraft_create::from_text("", instruction, (595., 842.), 14.).unwrap();
    let bytes = pdfcraft_cos::write_full(&fixture, &Default::default()).unwrap();
    std::fs::write(&original, &bytes).unwrap();
    let mut editor = Editor::open(&original).unwrap();
    let index = editor
        .blocks(0)
        .unwrap()
        .iter()
        .position(|block| block.editor_text == instruction)
        .expect("the instruction is editable");
    editor
        .rewrite(0, index, Some(corrected), &Default::default())
        .unwrap();
    editor.save(&copy).unwrap();

    let reopened = Editor::open(&copy).unwrap();
    assert!(reopened.text(0).unwrap().plain_text().contains(corrected));
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    assert_ne!(std::fs::read(&copy).unwrap(), bytes);
}

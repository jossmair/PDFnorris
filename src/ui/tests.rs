use super::*;

fn p0_key(ctx: &egui::Context, app: &mut App, key: Key, modifiers: Modifiers) -> egui::FullOutput {
    input_frame(
        ctx,
        app,
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
    );
    input_frame(
        ctx,
        app,
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers,
        }],
    )
}

fn p0_tab_to(ctx: &egui::Context, app: &mut App, label: &str) {
    for _ in 0..80 {
        let out = p0_key(ctx, app, Key::Tab, Modifiers::NONE);
        let tree = out.platform_output.accesskit_update.as_ref().unwrap();
        if tree
            .nodes
            .iter()
            .any(|(id, n)| *id == tree.focus && n.label() == Some(label))
        {
            return;
        }
    }
    panic!("Tab never reached {label}");
}

#[test]
fn p0_brand_keyboard_activation_and_help_focus_roundtrip() {
    for key in [Key::Enter, Key::Space] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        let original = app.editor.as_ref().unwrap().bytes.clone();
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        p0_tab_to(&ctx, &mut app, "Aide et réglages · F1");
        let opener = ctx.memory(|m| m.focused());
        p0_key(&ctx, &mut app, key, Modifiers::NONE);
        assert!(app.work.help_open, "{key:?} must open help");
        let out = input_frame(&ctx, &mut app, vec![]);
        let tree = out.platform_output.accesskit_update.as_ref().unwrap();
        assert!(
            tree.nodes
                .iter()
                .any(|(id, n)| *id == tree.focus && n.label() == Some("Fermer l’aide")),
            "Focus must enter help"
        );
        p0_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
        assert!(!app.work.help_open);
        input_frame(&ctx, &mut app, vec![]);
        assert_eq!(
            ctx.memory(|m| m.focused()),
            opener,
            "Closing help must restore focus"
        );
        assert_eq!(app.editor.as_ref().unwrap().bytes, original);
    }
}

#[test]
fn p0_modes_and_interface_sizes_expose_their_selected_state() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let out = input_frame(&ctx, &mut app, vec![]);
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    for (label, selected) in [("Lecture", true), ("Modifier", false), ("Pages", false)] {
        let n = &nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap()
            .1;
        assert_eq!(
            n.toggled(),
            Some(if selected {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            }),
            "Mode {label}"
        );
    }
    app.work.help_open = true;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let out = input_frame(&ctx, &mut app, vec![]);
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    for (label, selected) in [("Normale", true), ("Grande", false), ("Très grande", false)] {
        let n = &nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap()
            .1;
        assert_eq!(
            n.toggled(),
            Some(if selected {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            }),
            "Size {label}"
        );
    }
}

#[test]
fn page_number_exposes_both_a_label_and_its_numeric_value() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let out = input_frame(&ctx, &mut app, vec![]);
    let tree = out.platform_output.accesskit_update.unwrap();
    let page = tree
        .nodes
        .iter()
        .map(|(_, n)| n)
        .find(|n| n.label() == Some("Numéro de page"))
        .expect("named page control");
    assert_eq!(page.role(), egui::accesskit::Role::SpinButton);
    assert_eq!(page.numeric_value(), Some(1.0));
}

#[test]
fn p0_fullscreen_exposes_controls_on_tab_and_escape_closes_help_first() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_fullscreen(&ctx, true);
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![egui::Event::PointerGone]);
    }
    p0_key(&ctx, &mut app, Key::Tab, Modifiers::NONE);
    assert!(
        app.fullscreen.top_visible && app.fullscreen.zoom_visible,
        "Keyboard users need the hidden controls"
    );
    p0_tab_to(&ctx, &mut app, "Zoom du PDF");
    let zoom = app.zoom;
    p0_key(&ctx, &mut app, Key::ArrowUp, Modifiers::NONE);
    assert!(app.zoom > zoom, "Zoom must work without a wheel");
    p0_key(&ctx, &mut app, Key::F1, Modifiers::NONE);
    assert!(app.work.help_open);
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    p0_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
    assert!(
        !app.work.help_open && app.fullscreen.active,
        "Escape must close the top modal before fullscreen"
    );
    p0_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
    assert!(!app.fullscreen.active);
}

#[test]
fn p0_help_focused_controls_stay_inside_small_logical_viewports() {
    for size in [
        Vec2::new(760., 540.),
        Vec2::new(640., 360.),
        Vec2::new(426., 240.),
        Vec2::new(284., 160.),
    ] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.work.help_open = true;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        for label in ["Fermer l’aide", "Normale", "Grande", "Très grande"] {
            p0_tab_to(&ctx, &mut app, label);
            // egui scrolls the focused command into view on the following frame.
            for _ in 0..4 {
                input_frame(&ctx, &mut app, vec![]);
            }
            let out = input_frame(&ctx, &mut app, vec![]);
            let tree = out.platform_output.accesskit_update.as_ref().unwrap();
            let bounds = tree
                .nodes
                .iter()
                .find(|(id, n)| *id == tree.focus && n.label() == Some(label))
                .unwrap()
                .1
                .bounds()
                .unwrap();
            assert!(
                bounds.x0 >= 0.
                    && bounds.y0 >= 0.
                    && bounds.x1 <= size.x as f64
                    && bounds.y1 <= size.y as f64,
                "{label} outside {size:?}: {bounds:?}"
            );
        }
    }
}

#[test]
fn p0_recovery_escape_keeps_drafts_and_labels_identify_each_document() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let original = app.editor.as_ref().unwrap().bytes.clone();
    for name in ["Premier.pdf", "Second.pdf"] {
        app.work.journal.entries.push(pdfnorris::recovery::Entry {
            pdf: PathBuf::from("test-output/nonexistent.pdf"),
            metadata: pdfnorris::recovery::Metadata {
                name: name.into(),
                draft: String::new(),
                state: None,
                checkpoint: None,
            },
        });
    }
    app.work.show_recovery = true;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let out = input_frame(&ctx, &mut app, vec![]);
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    for label in ["Reprendre Premier.pdf", "Reprendre Second.pdf"] {
        assert!(
            nodes.iter().any(|(_, n)| n.label() == Some(label)),
            "Missing {label}"
        );
    }
    p0_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
    assert!(!app.work.show_recovery);
    assert_eq!(app.work.journal.entries.len(), 2);
    assert_eq!(app.editor.as_ref().unwrap().bytes, original);
    assert!(app.work.opening.is_none());
}
#[test]
fn history_budget_is_shared_by_active_and_inactive_tabs_without_changing_documents() {
    let (_, mut app) = setup();
    app.editor = None;
    app.documents.clear();
    let create = || {
        let doc = pdfcraft_create::blank(200., 300., 1).unwrap();
        let mut e =
            Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap())
                .unwrap();
        e.rotate_page(0, 90).unwrap();
        e
    };
    app.insert_document(create());
    let first = app.editor.as_ref().unwrap().bytes.clone();
    app.insert_document(create());
    let second = app.editor.as_ref().unwrap().bytes.clone();
    let budget = app.editor.as_ref().unwrap().history_bytes();
    app.enforce_history_budget(budget);
    assert_eq!(app.active_document, 1);
    assert_eq!(app.editor.as_ref().unwrap().bytes, second);
    assert!(app.editor.as_ref().unwrap().can_undo());
    app.activate_document(0);
    assert_eq!(app.editor.as_ref().unwrap().bytes, first);
    assert!(!app.editor.as_ref().unwrap().can_undo());
    assert!(app.editor.as_ref().unwrap().dirty());
}
fn input_frame(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>) -> egui::FullOutput {
    let mut out = ctx.run_ui(
        egui::RawInput {
            events,
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    out
}

fn page_test_setup(mode: Workspace) -> (egui::Context, App) {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let mut doc = pdfcraft_create::blank(420., 595., 5).unwrap();
    for page in 0..5 {
        pdfcraft_edit::add_content(
            &mut doc,
            page,
            &Content::Text(AddedText {
                rect: [20., 30., 300., 65.],
                text: format!("Page test {page}"),
                ..Default::default()
            }),
        )
        .unwrap();
    }
    app.editor = Some(
        Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap(),
    );
    app.raster
        .document(app.editor.as_ref().unwrap().bytes.clone(), true, None);
    app.set_workspace(&ctx, mode);
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    (ctx, app)
}
fn page_test_position(ctx: &egui::Context, app: &mut App, page: usize) -> Pos2 {
    let label = if app.workspace == Workspace::Pages {
        format!("Page {} · double-cliquer pour lire", page + 1)
    } else {
        format!("Lire la page {}", page + 1)
    };
    let out = input_frame(ctx, app, vec![]);
    let r = out
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(label.as_str()))
        .unwrap()
        .1
        .bounds()
        .unwrap();
    Pos2::new(((r.x0 + r.x1) / 2.) as f32, ((r.y0 + r.y1) / 2.) as f32)
}
fn page_test_click(
    ctx: &egui::Context,
    app: &mut App,
    page: usize,
    button: egui::PointerButton,
    modifiers: Modifiers,
) {
    let pos = page_test_position(ctx, app, page);
    for pressed in [true, false] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers,
                    },
                ],
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
    }
}

#[test]
fn thumbnails_support_ctrl_shift_and_context_group_duplication_in_all_workspaces() {
    for mode in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
        let (ctx, mut app) = page_test_setup(mode);
        page_test_click(
            &ctx,
            &mut app,
            0,
            egui::PointerButton::Primary,
            Modifiers::NONE,
        );
        page_test_click(
            &ctx,
            &mut app,
            2,
            egui::PointerButton::Primary,
            Modifiers::CTRL,
        );
        assert_eq!(app.selected_pages(), [0, 2]);
        page_test_click(
            &ctx,
            &mut app,
            1,
            egui::PointerButton::Primary,
            Modifiers {
                shift: true,
                ..Modifiers::NONE
            },
        );
        assert_eq!(app.selected_pages(), [1, 2]);
        page_test_click(
            &ctx,
            &mut app,
            0,
            egui::PointerButton::Primary,
            Modifiers {
                ctrl: true,
                shift: true,
                ..Modifiers::NONE
            },
        );
        assert_eq!(app.selected_pages(), [0, 1, 2]);
        let before = app.editor.as_ref().unwrap().bytes.clone();
        page_test_click(
            &ctx,
            &mut app,
            1,
            egui::PointerButton::Secondary,
            Modifiers::NONE,
        );
        assert_eq!(app.selected_pages(), [0, 1, 2]);
        click_named_control(&ctx, &mut app, "Dupliquer");
        assert_eq!(
            app.editor.as_ref().unwrap().info.pages.len(),
            8,
            "{:?}",
            app.message
        );
        assert_eq!(app.selected_pages(), [3, 4, 5]);
        app.undo_redo(false);
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
        assert!(!app.editor.as_ref().unwrap().can_undo());
        assert_eq!(app.selected_pages().len(), 1);
    }
}

#[test]
fn selected_page_groups_drag_together_and_keep_their_relative_order() {
    for mode in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
        let (ctx, mut app) = page_test_setup(mode);
        app.select_thumbnail(0, Modifiers::NONE);
        app.select_thumbnail(2, Modifiers::CTRL);
        let start = page_test_position(&ctx, &mut app, 0);
        let target = page_test_position(&ctx, &mut app, 1)
            + if mode == Workspace::Pages {
                Vec2::new(30., 0.)
            } else {
                Vec2::new(0., 25.)
            };
        let before = app.editor.as_ref().unwrap().bytes.clone();
        drag_pointer(&ctx, &mut app, start, target);
        let e = app.editor.as_ref().unwrap();
        assert_ne!(e.bytes, before, "{:?}", app.message);
        for (page, expected) in [1, 0, 2, 3, 4].into_iter().enumerate() {
            assert!(
                e.text(page)
                    .unwrap()
                    .plain_text()
                    .contains(&format!("Page test {expected}"))
            );
        }
        assert_eq!(app.selected_pages(), [1, 2]);
        app.undo_redo(false);
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
        assert!(!app.editor.as_ref().unwrap().can_undo());
    }
}

#[test]
fn page_extraction_opens_an_unsaved_independent_tab_and_retains_source_selection() {
    let (ctx, mut app) = page_test_setup(Workspace::Pages);
    app.select_thumbnail(0, Modifiers::NONE);
    app.select_thumbnail(2, Modifiers::CTRL);
    let source = app.editor.as_ref().unwrap().bytes.clone();
    page_test_click(
        &ctx,
        &mut app,
        0,
        egui::PointerButton::Secondary,
        Modifiers::NONE,
    );
    click_named_control(&ctx, &mut app, "Extraire vers un nouveau PDF");
    assert_eq!(app.documents.len(), 2);
    assert_eq!(app.active_document, 1);
    let extracted = app.editor.as_ref().unwrap();
    assert_eq!(extracted.info.pages.len(), 2);
    assert!(extracted.dirty());
    assert!(!extracted.can_undo());
    assert!(app.activate_document(0));
    assert_eq!(app.editor.as_ref().unwrap().bytes, source);
    assert!(!app.editor.as_ref().unwrap().dirty());
    assert_eq!(app.selected_pages(), [0, 2]);
    assert!(app.activate_document(1));
    assert_eq!(app.selected_pages(), [0]);
}

#[test]
fn keyboard_page_selection_deletion_and_escape_protect_the_whole_document() {
    let (ctx, mut app) = page_test_setup(Workspace::Pages);
    let key = |ctx: &egui::Context, app: &mut App, key, modifiers| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers,
                    },
                ],
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        input_frame(
            ctx,
            app,
            vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers,
            }],
        );
    };
    let before = app.editor.as_ref().unwrap().bytes.clone();
    key(&ctx, &mut app, Key::A, Modifiers::CTRL);
    assert_eq!(app.selected_pages(), [0, 1, 2, 3, 4]);
    key(&ctx, &mut app, Key::Delete, Modifiers::NONE);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    assert!(!app.editor.as_ref().unwrap().can_undo());
    key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
    assert_eq!(app.selected_pages(), [0]);
    key(
        &ctx,
        &mut app,
        Key::ArrowRight,
        Modifiers {
            shift: true,
            ..Modifiers::NONE
        },
    );
    assert_eq!(app.selected_pages(), [0, 1]);
    key(&ctx, &mut app, Key::Delete, Modifiers::NONE);
    assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 3);
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}
fn pointer_button(pos: Pos2, button: egui::PointerButton, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
fn drag_pointer(ctx: &egui::Context, app: &mut App, start: Pos2, end: Pos2) {
    input_frame(
        ctx,
        app,
        vec![
            egui::Event::PointerMoved(start),
            pointer_button(start, egui::PointerButton::Primary, true),
        ],
    );
    input_frame(ctx, app, vec![egui::Event::PointerMoved(end)]);
    input_frame(
        ctx,
        app,
        vec![pointer_button(end, egui::PointerButton::Primary, false)],
    );
}
fn sheet_origin(app: &App) -> Pos2 {
    let p = &app.editor.as_ref().unwrap().info.pages[app.page];
    Pos2::new(
        app.canvas.left()
            + app.pan_margin.x
            + ((app.canvas.width() - 18. - p.width * app.zoom) / 2.).max(0.)
            - app.scroll_offset.x,
        app.canvas.top() + app.pan_margin.y - app.scroll_offset.y
            + if app.editor.as_ref().unwrap().info.pages.len() == 1 {
                ((app.canvas.height() - p.height * app.zoom) / 2.).max(0.)
            } else {
                0.
            },
    )
}

#[test]
fn text_insertion_requires_a_drag_and_keeps_an_existing_property_panel_during_placement() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Text);
    app.fit = Fit::Manual;
    app.zoom = 0.65;
    input_frame(&ctx, &mut app, vec![]);
    let blank = sheet_origin(&app) + Vec2::new(90., 330.) * app.zoom;
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(blank),
                pointer_button(blank, egui::PointerButton::Primary, pressed),
            ],
        );
    }
    assert!(
        app.inline.is_none() && app.selected.is_none(),
        "A single click must not invent a default-sized text frame"
    );
    app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert!(app.right_rect.is_positive());
    let origin = sheet_origin(&app);
    let start = origin + Vec2::new(90., 330.) * app.zoom;
    let end = origin + Vec2::new(330., 430.) * app.zoom;
    input_frame(
        &ctx,
        &mut app,
        vec![
            egui::Event::PointerMoved(start),
            pointer_button(start, egui::PointerButton::Primary, true),
        ],
    );
    input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(end)]);
    input_frame(&ctx, &mut app, vec![]);
    assert!(
        app.right_rect.is_positive(),
        "Placement must keep the already open panel"
    );
    assert!(
        (sheet_origin(&app) - origin).length() < 0.2,
        "The page moved under the held pointer"
    );
    input_frame(
        &ctx,
        &mut app,
        vec![pointer_button(end, egui::PointerButton::Primary, false)],
    );
    let p = &app.editor.as_ref().unwrap().info.pages[0];
    let selection = app.selected.as_ref().unwrap();
    assert!(matches!(selection.target, Target::New));
    assert!((selection.view_rect(p).size() - Vec2::new(240., 100.)).length() < 0.2);
}

#[test]
fn zoom_buttons_keep_the_pdf_point_at_the_canvas_center_during_text_editing() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.fit = Fit::Manual;
    app.zoom = 1.5;
    app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app
            .inline
            .as_ref()
            .is_some_and(|i| i.screen.is_positive() && !i.focus)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    app.scroll_offset = Vec2::new(120., 220.);
    for _ in 0..2 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let point = (app.canvas.center() - sheet_origin(&app)) / app.zoom;
    for label in ["Augmenter le zoom", "Réduire le zoom"] {
        click_named_control(&ctx, &mut app, label);
        input_frame(&ctx, &mut app, vec![]);
        let after = (app.canvas.center() - sheet_origin(&app)) / app.zoom;
        assert!(
            (after - point).length() < 1.,
            "{label}: {point:?} became {after:?}"
        );
        assert!(app.inline.is_some());
        assert!(
            ctx.memory(|memory| memory.has_focus(egui::Id::new("direct-text"))),
            "Zoom controls must return to the text caret"
        );
    }
}

#[test]
fn clicking_the_start_of_source_text_places_the_caret_there_before_typing() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Edit);
    app.fit = Fit::Manual;
    app.zoom = 1.;
    input_frame(&ctx, &mut app, vec![]);
    let p = &app.editor.as_ref().unwrap().info.pages[0];
    let r = app.selection_for(0, Target::Block(0)).unwrap().view_rect(p);
    let pos = sheet_origin(&app) + Vec2::new(r.left() + 1., r.center().y) * app.zoom;
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Primary, pressed),
            ],
        );
    }
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app
            .inline
            .as_ref()
            .is_some_and(|i| i.screen.is_positive() && !i.focus)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let cursor = app.inline.as_ref().unwrap().cursor.unwrap();
    assert!(
        cursor.primary.index.0 <= 1,
        "Clicking the start jumped to {cursor:?}"
    );
    input_frame(&ctx, &mut app, vec![egui::Event::Text("Début ".into())]);
    assert!(
        app.inline
            .as_ref()
            .unwrap()
            .selection
            .draft
            .starts_with("Début ")
    );
}
#[test]
fn reading_double_click_selects_word_triple_click_selects_line_and_blank_clears() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Read);
    app.set_tool(&ctx, Tool::Select);
    input_frame(&ctx, &mut app, vec![]);
    let text = app.editor.as_ref().unwrap().text(0).unwrap();
    let glyph = &text.glyphs[1];
    let pos = sheet_origin(&app)
        + Vec2::new(
            (glyph.rect[0] + glyph.rect[2]) * 0.5,
            (glyph.rect[1] + glyph.rect[3]) * 0.5,
        ) * app.zoom;
    let click = |app: &mut App, pos| {
        input_frame(
            &ctx,
            app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Primary, true),
            ],
        );
        input_frame(
            &ctx,
            app,
            vec![pointer_button(pos, egui::PointerButton::Primary, false)],
        );
    };
    click(&mut app, pos);
    click(&mut app, pos);
    let (_, a, b) = app.text_selection.unwrap();
    assert_eq!(text.text_of(a..b + 1), "Texte");
    click(&mut app, pos);
    let (_, a, b) = app.text_selection.unwrap();
    assert_eq!(text.text_of(a..b + 1), "Texte original à corriger.");
    let end = text.find("original")[0].end - 1;
    let [x0, y0, x1, y1] = text.glyphs[end].rect;
    let until = sheet_origin(&app) + Vec2::new(x0 + x1, y0 + y1) * (app.zoom * 0.5);
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::ModifiersChanged(Modifiers::SHIFT),
                egui::Event::PointerMoved(until),
                egui::Event::PointerButton {
                    pos: until,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::SHIFT,
                },
            ],
        );
    }
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::ModifiersChanged(Modifiers::NONE)],
    );
    let (_, a, b) = app.text_selection.unwrap();
    assert_eq!(text.text_of(a..b + 1), "Texte original");
    let blank = sheet_origin(&app) + Vec2::new(15., 200.) * app.zoom;
    click(&mut app, blank);
    assert!(app.text_selection.is_none());
    assert!(!app.editor.as_ref().unwrap().can_undo());
}

#[test]
fn reading_cursor_is_an_ibeam_over_text_and_an_arrow_over_blank_page_and_margin() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Read);
    app.set_tool(&ctx, Tool::Select);
    input_frame(&ctx, &mut app, vec![]);
    let text = app.editor.as_ref().unwrap().text(0).unwrap();
    let glyph = text
        .glyphs
        .iter()
        .find(|g| !g.text.trim().is_empty())
        .unwrap();
    let at = sheet_origin(&app)
        + Vec2::new(
            (glyph.rect[0] + glyph.rect[2]) * 0.5,
            (glyph.rect[1] + glyph.rect[3]) * 0.5,
        ) * app.zoom;
    for (pos, cursor) in [
        (at, egui::CursorIcon::Text),
        (
            sheet_origin(&app) + Vec2::new(15., 200.) * app.zoom,
            egui::CursorIcon::Default,
        ),
        (
            app.canvas.min + Vec2::new(1., 2.),
            egui::CursorIcon::Default,
        ),
    ] {
        let out = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(pos)]);
        assert_eq!(out.platform_output.cursor_icon, cursor);
    }
}
#[test]
fn selected_objects_use_a_move_cross_before_and_during_drag() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Select);
    input_frame(&ctx, &mut app, vec![]);
    let p = app.editor.as_ref().unwrap().info.pages[0].clone();
    let block = app
        .selection_for(0, Target::Block(0))
        .unwrap()
        .view_rect(&p);
    let origin = sheet_origin(&app);
    let zoom = app.zoom;
    drag_pointer(
        &ctx,
        &mut app,
        origin + (block.min.to_vec2() - Vec2::splat(8.)) * zoom,
        origin + (block.max.to_vec2() + Vec2::splat(8.)) * zoom,
    );
    input_frame(&ctx, &mut app, vec![]);
    let center = sheet_origin(&app) + block.center().to_vec2() * app.zoom;
    let out = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(center)]);
    assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Move);
    let out = input_frame(
        &ctx,
        &mut app,
        vec![pointer_button(center, egui::PointerButton::Primary, true)],
    );
    assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Move);
    input_frame(
        &ctx,
        &mut app,
        vec![pointer_button(center, egui::PointerButton::Primary, false)],
    );
}
#[test]
fn diagonal_polygon_is_selected_as_a_line_then_dragged_resized_and_restyled() {
    use pdfnorris::drawing::{Kind, StrokeStyle};
    for tool in [Tool::Select, Tool::Edit, Tool::Move, Tool::Draw] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        let e = if let Some(path) = std::env::var_os("PDFINATOR_OBLIQUE_PDF") {
            Editor::open(std::path::Path::new(&path)).unwrap()
        } else {
            let mut e = app.editor.take().unwrap();
            let p = pdfcraft_model::pages(&e.doc).remove(0);
            let old = p.dict.get(b"Contents").unwrap().clone();
            let raw=b"q 20 400 160 150 re W n 1 1 1 rg 21 401 158 148 re f 0 g 40 449.7 m 140 499.7 l 140.3 500.3 l 40.3 450.3 l h f Q";
            let s = e
                .doc
                .add(pdfcraft_cos::Object::Stream(pdfcraft_cos::Stream::flate(
                    pdfcraft_cos::Dict::new(),
                    raw,
                )));
            e.doc
                .update_dict(p.obj, |d| {
                    d.set(
                        b"Contents".to_vec(),
                        pdfcraft_cos::Object::Array(vec![old, pdfcraft_cos::Object::Ref(s)]),
                    )
                })
                .unwrap();
            Editor::from_bytes(pdfcraft_cos::write_full(&e.doc, &Default::default()).unwrap())
                .unwrap()
        };
        let before = e.bytes.clone();
        let line = e
            .drawings(0)
            .unwrap()
            .into_iter()
            .find(|i| {
                i.drawing.kind == Kind::Line
                    && i.drawing.u[0].abs() > 20.
                    && i.drawing.u[1].abs() > 20.
            })
            .unwrap();
        app.editor = Some(e);
        app.raster
            .document(app.editor.as_ref().unwrap().bytes.clone(), true, None);
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.drawing.mode = None;
        app.fit = Fit::Manual;
        app.zoom = 0.6;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1080., 1100.))),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let p = app.editor.as_ref().unwrap().info.pages[0].clone();
        let points = line.drawing.view_points(&p);
        if tool == Tool::Select && std::env::var_os("PDFINATOR_OBLIQUE_PDF").is_none() {
            // Inside the bounding box but far away from the segment.
            let blank = sheet_origin(&app) + Vec2::new(points[0][0] + 5., points[1][1]) * app.zoom;
            input_frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(blank),
                    pointer_button(blank, egui::PointerButton::Primary, true),
                ],
            );
            input_frame(
                &ctx,
                &mut app,
                vec![pointer_button(blank, egui::PointerButton::Primary, false)],
            );
            assert!(app.drawing.selected.is_empty());
            if let pdfnorris::drawing::Target::Path(id, _) = line.target {
                assert!(
                    !app.marquee
                        .selected
                        .iter()
                        .any(|i| i.target == pdfnorris::selection::Target::Paint(id))
                );
            }
            // Allow the properties panel to open and the page to recenter
            // before computing the next pointer position. Keep the selection.
            for _ in 0..3 {
                input_frame(&ctx, &mut app, vec![]);
            }
        }
        let mid = (Pos2::new(points[0][0], points[0][1])
            + Pos2::new(points[1][0], points[1][1]).to_vec2())
            * 0.5;
        let pos = sheet_origin(&app) + mid.to_vec2() * app.zoom;
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Primary, true),
            ],
        );
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(pos, egui::PointerButton::Primary, false)],
        );
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        assert_eq!(app.drawing.selected.len(), 1, "{tool:?}: {:?}", app.message);
        assert_eq!(
            app.drawing.selected[0].drawing.kind,
            Kind::Line,
            "The oblique line must win over its white background"
        );
        if tool == Tool::Select && std::env::var_os("PDFINATOR_OBLIQUE_PDF").is_none() {
            for add in [true, false] {
                let pos =
                    sheet_origin(&app) + Vec2::new(points[0][0] + 5., points[1][1]) * app.zoom;
                for pressed in [true, false] {
                    let mut output = ctx.run_ui(
                        egui::RawInput {
                            events: vec![
                                egui::Event::ModifiersChanged(Modifiers::SHIFT),
                                egui::Event::PointerMoved(pos),
                                egui::Event::PointerButton {
                                    pos,
                                    button: egui::PointerButton::Primary,
                                    pressed,
                                    modifiers: Modifiers::SHIFT,
                                },
                            ],
                            ..Default::default()
                        },
                        |ui| app.frame_ui(ui),
                    );
                    output.textures_delta.clear();
                }
                input_frame(
                    &ctx,
                    &mut app,
                    vec![egui::Event::ModifiersChanged(Modifiers::NONE)],
                );
                for _ in 0..3 {
                    input_frame(&ctx, &mut app, vec![]);
                }
                if add {
                    assert_eq!(app.marquee.selected.len(), 2);
                } else {
                    assert!(app.marquee.selected.is_empty());
                    assert_eq!(app.drawing.selected[0].target, line.target);
                }
            }
            assert_eq!(app.editor.as_ref().unwrap().bytes, before);
        }
        let pos = sheet_origin(&app) + mid.to_vec2() * app.zoom;
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Primary, true),
            ],
        );
        let end = pos + Vec2::new(80., 50.);
        let output = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(end)]);
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::Move,
            "{tool:?}"
        );
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(end, egui::PointerButton::Primary, false)],
        );
        for _ in 0..200 {
            input_frame(&ctx, &mut app, vec![]);
            if app.drawing.drag.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.message.is_none(), "{tool:?}: {:?}", app.message);
        assert_eq!(app.drawing.selected.len(), 1);
        let moved = app.drawing.selected[0].drawing.clone();
        assert!((moved.a[0] - line.drawing.a[0]).abs() > 50.);
        let endpoint = moved.view_points(&p)[1];
        let end = sheet_origin(&app) + Vec2::new(endpoint[0], endpoint[1]) * app.zoom;
        drag_pointer(&ctx, &mut app, end, end + Vec2::new(25., -20.));
        for _ in 0..200 {
            input_frame(&ctx, &mut app, vec![]);
            if app.drawing.drag.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.message.is_none(), "{:?}", app.message);
        let updated = app.drawing.selected.clone();
        assert_ne!(updated[0].drawing.u, moved.u);
        let click = |app: &mut App, label: &str| {
            let out = input_frame(&ctx, app, vec![]);
            let b = out
                .platform_output
                .accesskit_update
                .as_ref()
                .unwrap()
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .unwrap_or_else(|| panic!("Missing {label}"))
                .1
                .bounds()
                .unwrap();
            let pos = Pos2::new((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.);
            input_frame(
                &ctx,
                app,
                vec![
                    egui::Event::PointerMoved(pos),
                    pointer_button(pos, egui::PointerButton::Primary, true),
                ],
            );
            input_frame(
                &ctx,
                app,
                vec![pointer_button(pos, egui::PointerButton::Primary, false)],
            );
        };
        click(&mut app, "Choisir une épaisseur");
        click(&mut app, "4,5 pt");
        click(&mut app, "Choisir un type de trait");
        click(&mut app, "Pointillés");
        click(&mut app, "Rouge");
        assert!(app.message.is_none(), "{:?}", app.message);
        assert!(
            app.editor
                .as_ref()
                .unwrap()
                .drawings(0)
                .unwrap()
                .iter()
                .any(|i| (i.drawing.width - 4.5).abs() < 0.01
                    && i.drawing.style == StrokeStyle::Dotted
                    && (i.drawing.color[0] - 0.8).abs() < 0.001)
        );
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("test-output/46-interface-oblique-{tool:?}.pdf"));
        app.editor.as_mut().unwrap().save(&path).unwrap();
        for _ in 0..5 {
            app.undo_redo(false);
        }
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    }
}
#[test]
fn block_border_and_corner_open_clipboard_menu_and_delete_removes_source_with_undo() {
    for corner in [false, true] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.set_workspace(&ctx, Workspace::Edit);
        app.fit = Fit::Manual;
        app.zoom = 0.7;
        let before = app.editor.as_ref().unwrap().bytes.clone();
        app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
        for _ in 0..100 {
            input_frame(&ctx, &mut app, vec![]);
            if app
                .inline
                .as_ref()
                .is_some_and(|i| i.screen.is_finite() && i.screen.is_positive())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let bounds = app.inline.as_ref().unwrap().screen;
        assert!(
            bounds.is_finite() && bounds.is_positive(),
            "Inline not visible: {bounds:?}, canvas {:?}",
            app.canvas
        );
        let pos = if corner {
            bounds.right_bottom()
        } else {
            bounds.center_top()
        };
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Secondary, true),
            ],
        );
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(pos, egui::PointerButton::Secondary, false)],
        );
        let out = input_frame(&ctx, &mut app, vec![]);
        let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
        for name in [
            "Copier Ctrl+C",
            "Couper Ctrl+X",
            "Coller Ctrl+V",
            "Supprimer Suppr",
        ] {
            assert!(
                nodes.iter().any(|(_, node)| node.label() == Some(name)),
                "Missing {name}"
            );
        }
        assert!(
            app.drag.is_none(),
            "A right click must never start dragging"
        );
        click_named_control(&ctx, &mut app, "Copier Ctrl+C");
        assert!(app.copied_block.is_some());
        // Selecting the border leaves character editing, so Delete removes the block.
        let out = input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        drop(out);
        let e = app.editor.as_mut().unwrap();
        assert!(
            e.text(0).unwrap().plain_text().trim().is_empty(),
            "{:?}",
            app.message
        );
        assert!(app.selected.is_none());
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("test-output/26-bloc-supprime.pdf");
        e.save(&path).unwrap();
        assert!(
            Editor::open(&path)
                .unwrap()
                .text(0)
                .unwrap()
                .plain_text()
                .trim()
                .is_empty()
        );
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
    }
}
#[test]
fn context_menu_cut_and_paste_keep_an_editable_block() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.selected = app.selection_for(0, Target::Block(0));
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let s = app.selected.as_ref().unwrap();
    let r = s.view_rect(&app.editor.as_ref().unwrap().info.pages[0]);
    let pos = sheet_origin(&app) + r.center_top().to_vec2() * app.zoom;
    input_frame(
        &ctx,
        &mut app,
        vec![
            egui::Event::PointerMoved(pos),
            pointer_button(pos, egui::PointerButton::Secondary, true),
        ],
    );
    input_frame(
        &ctx,
        &mut app,
        vec![pointer_button(pos, egui::PointerButton::Secondary, false)],
    );
    click_named_control(&ctx, &mut app, "Couper Ctrl+X");
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .trim()
            .is_empty()
    );
    app.paste_copied_block();
    assert!(app.selected.is_some());
    assert_eq!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .matches("original")
            .count(),
        1
    );
    let s = app.selected.clone().unwrap();
    app.begin_text(&ctx, s);
    let selection = &mut app.inline.as_mut().unwrap().selection;
    let replacement = "Bloc collé puis modifié.";
    pdfnorris::rich::remap(&mut selection.rich, &selection.draft, replacement);
    selection.draft = replacement.into();
    assert!(app.finish_text(), "{:?}", app.message);
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("puis modifié")
    );
}
#[test]
fn new_text_box_can_be_drawn_moved_and_resized_while_empty_then_typed_and_saved() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Text);
    app.fit = Fit::Manual;
    app.zoom = 0.6;
    input_frame(&ctx, &mut app, vec![]);
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let origin = sheet_origin(&app);
    let zoom = app.zoom;
    drag_pointer(
        &ctx,
        &mut app,
        origin + Vec2::new(80., 300.) * zoom,
        origin + Vec2::new(380., 450.) * zoom,
    );
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert!(app.finish_text());
    let s = app
        .selected
        .clone()
        .expect("The empty frame must survive leaving text input");
    assert!(matches!(s.target, Target::New));
    assert!(s.draft.is_empty());
    let p = app.editor.as_ref().unwrap().info.pages[0].clone();
    let original = s.view_rect(&p);
    assert!((original.width() - 300.).abs() < 1., "{original:?}");
    assert!((original.height() - 150.).abs() < 1., "{original:?}");
    let edge = sheet_origin(&app) + original.center_top().to_vec2() * app.zoom;
    drag_pointer(&ctx, &mut app, edge, edge + Vec2::new(30., 18.));
    let moved = app.selected.as_ref().unwrap().view_rect(&p);
    assert!(
        (moved.min - original.min - Vec2::new(50., 30.)).length() < 1.,
        "{original:?} -> {moved:?}"
    );
    let corner = sheet_origin(&app) + moved.right_bottom().to_vec2() * app.zoom;
    drag_pointer(&ctx, &mut app, corner, corner + Vec2::new(24., 12.));
    let resized = app.selected.as_ref().unwrap().view_rect(&p);
    assert!((resized.size() - moved.size() - Vec2::new(40., 20.)).length() < 1.);
    assert_eq!(
        app.editor.as_ref().unwrap().bytes,
        before,
        "An empty draft must not alter the PDF"
    );
    assert!(!app.editor.as_ref().unwrap().dirty());
    let selected = app.selected.clone().unwrap();
    app.begin_text(&ctx, selected);
    app.inline.as_mut().unwrap().selection.draft = "Été français : œ, ç et à.".into();
    assert!(app.finish_text(), "{:?}", app.message);
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/26-cadre-trace.pdf");
    app.editor.as_mut().unwrap().save(&path).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert!(
        reopened
            .text(0)
            .unwrap()
            .plain_text()
            .contains("Été français")
    );
    assert_eq!(
        reopened
            .text(0)
            .unwrap()
            .plain_text()
            .matches("français")
            .count(),
        1
    );
}
fn setup() -> (egui::Context, App) {
    let ctx = egui::Context::default();
    let mut app = App::from_context(&ctx, None);
    let d =
        pdfcraft_create::from_text("UI", "Texte original à corriger.", (595., 842.), 14.).unwrap();
    let bytes = pdfcraft_cos::write_full(&d, &pdfcraft_cos::SaveOptions::default()).unwrap();
    app.editor = Some(Editor::from_bytes(bytes).unwrap());
    app.raster
        .document(app.editor.as_ref().unwrap().bytes.clone(), true, None);
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1080., 720.))),
            ..Default::default()
        },
        |ui| {
            app.frame_ui(ui);
        },
    );
    output.textures_delta.clear();
    (ctx, app)
}
#[test]
fn selection_rectangle_moves_text_grid_arrowheads_and_image_together_at_three_zooms() {
    use pdfnorris::selection::Target as Mixed;
    for (zoom, tool) in [0.5, 0.8, 1.4]
        .into_iter()
        .flat_map(|zoom| [Tool::Select, Tool::Edit].map(|tool| (zoom, tool)))
    {
        let (ctx, mut app) = setup();
        let editor = if let Some(path) = std::env::var_os("PDFINATOR_REGRESSION_PDF") {
            Editor::open(std::path::Path::new(&path)).unwrap()
        } else {
            let d = pdfcraft_create::from_text("Graphique", "A B C", (595., 842.), 12.).unwrap();
            let mut e =
                Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap())
                    .unwrap();
            let b = e.blocks(0).unwrap().remove(0);
            e.move_block(0, 0, [360. - b.rect[0], 610. - b.rect[1]])
                .unwrap();
            let p = pdfcraft_model::pages(&e.doc)[0].clone();
            let old = p.dict.get(b"Contents").unwrap().clone();
            let mut raw = String::from("q 325 547 210 125 re W n 0.6 G 0.5 w\n");
            for x in (325..=535).step_by(15) {
                raw.push_str(&format!("{x} 547 m {x} 672 l S\n"));
            }
            for y in (547..=672).step_by(15) {
                raw.push_str(&format!("325 {y} m 535 {y} l S\n"));
            }
            raw.push_str("Q 0 g 425 680 m 421 671 l 429 671 l h f\n");
            let r = e
                .doc
                .add(pdfcraft_cos::Object::Stream(pdfcraft_cos::Stream::flate(
                    pdfcraft_cos::Dict::new(),
                    raw.as_bytes(),
                )));
            e.doc
                .update_dict(p.obj, |d| {
                    d.set(
                        b"Contents".to_vec(),
                        pdfcraft_cos::Object::Array(vec![old, pdfcraft_cos::Object::Ref(r)]),
                    )
                })
                .unwrap();
            Editor::from_bytes(pdfcraft_cos::write_full(&e.doc, &Default::default()).unwrap())
                .unwrap()
        };
        let original = editor.bytes.clone();
        let text = (0..editor.info.pages.len())
            .map(|p| editor.text(p).unwrap().plain_text())
            .collect::<Vec<_>>();
        app.editor = Some(editor);
        app.raster.document(original.clone(), true, None);
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = zoom;
        app.thumbnails = false;
        for _ in 0..4 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let screen = |app: &App, user: [f32; 2]| {
            let p = &app.editor.as_ref().unwrap().info.pages[0];
            let v = p.user_to_view(user[0], user[1]);
            sheet_origin(app) + Vec2::new(v[0], v[1]) * app.zoom
        };
        let start = screen(&app, [315., 690.]);
        let end = screen(&app, [550., 540.]);
        drag_pointer(&ctx, &mut app, start, end);
        assert!(
            app.marquee.selected.len() >= 20,
            "zoom {zoom}, selected {:?}, message {:?}",
            app.marquee.selected,
            app.message
        );
        assert!(app.marquee.selected.iter().any(|i| matches!(
            i.target,
            Mixed::Object(pdfcraft_edit::ObjectTarget {
                kind: ObjectKind::Text,
                ..
            })
        )));
        assert!(
            app.marquee
                .selected
                .iter()
                .any(|i| matches!(i.target, Mixed::Paint(_)))
        );
        for _ in 0..1000 {
            input_frame(&ctx, &mut app, vec![]);
            if app.marquee.preview_ready() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            app.marquee.preview_ready(),
            "Mixed preview failed under parallel rendering load: {:?}",
            app.message
        );
        let selected = app.marquee.selected.clone();
        let start = screen(&app, [430., 615.]);
        let delta = Vec2::new(12. * zoom, 18. * zoom);
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(start),
                pointer_button(start, egui::PointerButton::Primary, true),
            ],
        );
        let output = input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(start + delta)],
        );
        assert_eq!(output.platform_output.cursor_icon, egui::CursorIcon::Move);
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(
                start + delta,
                egui::PointerButton::Primary,
                false,
            )],
        );
        assert!(app.message.is_none(), "{:?}", app.message);
        let e = app.editor.as_mut().unwrap();
        let moved = e.selection_items(0).unwrap();
        for old in selected {
            let expected = [
                old.rect[0] + 12.,
                old.rect[1] - 18.,
                old.rect[2] + 12.,
                old.rect[3] - 18.,
            ];
            assert!(
                moved.iter().any(|i| i
                    .rect
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| (*a - b).abs() < 0.1)),
                "Missing {:?} at zoom {zoom}",
                old
            );
        }
        for (page, original) in text.iter().enumerate() {
            // Moving a diagram changes its spatial reading order relative to the
            // exercise's dotted answer lines. Preserve every non-whitespace glyph.
            let glyphs = |s: String| {
                let mut c = s.chars().filter(|c| !c.is_whitespace()).collect::<Vec<_>>();
                c.sort_unstable();
                c
            };
            assert_eq!(
                glyphs(e.text(page).unwrap().plain_text()),
                glyphs(original.clone())
            );
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "test-output/30-selection-graphique-{}.pdf",
            (zoom * 100.) as u32
        ));
        e.save(&path).unwrap();
        let reopened = Editor::open(&path).unwrap();
        assert_eq!(reopened.info.pages.len(), text.len());
        app.undo_redo(false);
        assert_eq!(app.editor.as_ref().unwrap().bytes, original);
        if zoom == 0.8 {
            // Undo clears the selection and closes the contextual panel.
            input_frame(&ctx, &mut app, vec![]);
            let start = screen(&app, [-12., 810.]);
            let end = screen(&app, [560., 540.]);
            drag_pointer(&ctx, &mut app, start, end);
            assert!(
                app.marquee.selected.len() >= 20,
                "A rectangle may start in the gray margin"
            );
            input_frame(
                &ctx,
                &mut app,
                vec![egui::Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::CTRL,
                }],
            );
            assert_eq!(
                app.marquee.selected.len(),
                app.editor
                    .as_ref()
                    .unwrap()
                    .selection_items(0)
                    .unwrap()
                    .len()
            );
        }
    }
}
#[test]
fn writer_frames_select_move_resize_and_change_width_directly_in_modifier() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let original = if let Some(path) = std::env::var_os("PDFINATOR_REGRESSION_PDF") {
        Editor::open(std::path::Path::new(&path)).unwrap()
    } else {
        let mut d = pdfcraft_create::blank(595., 842., 2).unwrap();
        let p = pdfcraft_model::pages(&d)[1].obj;
        let s = d.add(pdfcraft_cos::Object::Stream(pdfcraft_cos::Stream::flate(pdfcraft_cos::Dict::new(),
            b"q 0 0.1 595.2 841.8 re W* n 1 w 0 G 437.3 677.8 m 293.5 677.8 l 293.5 827.2 l 581 827.2 l 581 677.8 l 437.3 677.8 l h S 437.6 488.3 m 293.5 488.3 l 293.5 657 l 581.6 657 l 581.6 488.3 l 437.6 488.3 l h S 392.7 780.5 m 400.7 772.5 l S 399.6 781.4 m 393.8 771.7 l S Q")));
        d.update_dict(p, |p| {
            p.set(b"Contents".to_vec(), pdfcraft_cos::Object::Ref(s))
        })
        .unwrap();
        Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap()
    };
    let before = original.bytes.clone();
    let text = (0..original.info.pages.len())
        .map(|p| original.text(p).unwrap().plain_text())
        .collect::<Vec<_>>();
    let items = original.drawings(1).unwrap();
    let top = items
        .iter()
        .find(|i| (i.drawing.a[1] - 827.2).abs() < 0.1 && i.drawing.u[0] > 280.)
        .expect("Frame shown in the screenshot must be editable")
        .drawing
        .clone();
    let count = items.len();
    app.raster.document(original.bytes.clone(), true, None);
    app.editor = Some(original);
    app.set_workspace(&ctx, Workspace::Edit);
    app.fit = Fit::Manual;
    app.zoom = 0.7;
    app.thumbnails = false;
    app.page = 1;
    app.jump = Some(1);
    for _ in 0..90 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let screen = |app: &App, point: [f64; 2]| {
        let e = app.editor.as_ref().unwrap();
        let p = &e.info.pages[1];
        let q = p.user_to_view(point[0] as f32, point[1] as f32);
        Pos2::new(
            app.canvas.left() + ((app.canvas.width() - 18. - p.width * app.zoom) / 2.).max(0.)
                - app.scroll_offset.x
                + q[0] * app.zoom,
            app.canvas.top() + e.info.pages[0].height * app.zoom + 20. - app.scroll_offset.y
                + q[1] * app.zoom,
        )
    };
    let at = screen(&app, top.at(0.5, 0.));
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(at),
                pointer_button(at, egui::PointerButton::Primary, pressed),
            ],
        );
    }
    assert_eq!(app.tool, Tool::Edit);
    assert_eq!(app.drawing.selected.len(), 1, "{:?}", app.message);
    assert!(app.inline.is_none() && app.selected.is_none());
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let start = screen(&app, top.at(0.5, 0.));
    drag_pointer(&ctx, &mut app, start, start + Vec2::new(7., 14.));
    assert_eq!(app.drawing.selected.len(), 1, "{:?}", app.message);
    let moved = app.drawing.selected[0].drawing.clone();
    assert!(
        (moved.a[0] - top.a[0] - 10.).abs() < 0.1 && (moved.a[1] - top.a[1] + 20.).abs() < 0.1,
        "{top:?} -> {moved:?}"
    );
    for _ in 0..100 {
        input_frame(&ctx, &mut app, vec![]);
        if app.drawing.drag.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let end = screen(&app, moved.at(1., 0.));
    drag_pointer(&ctx, &mut app, end, end + Vec2::new(-14., 0.));
    let resized = app.drawing.selected[0].drawing.clone();
    assert!((resized.u[0] - moved.u[0] + 20.).abs() < 0.1);
    click_named_control(&ctx, &mut app, "Choisir une épaisseur");
    click_named_control(&ctx, &mut app, "3 pt");
    assert!(
        (app.drawing.selected[0]
            .drawing
            .view_width(&app.editor.as_ref().unwrap().info.pages[1])
            - 3.)
            .abs()
            < 0.01
    );
    let e = app.editor.as_mut().unwrap();
    assert_eq!(
        e.drawings(1).unwrap().len(),
        count,
        "No duplicate stroke must remain"
    );
    assert_eq!(
        (0..e.info.pages.len())
            .map(|p| e.text(p).unwrap().plain_text())
            .collect::<Vec<_>>(),
        text
    );
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test-output/27-selection-traits.pdf");
    e.save(&path).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.drawings(1).unwrap().len(), count);
    assert!(
        reopened
            .drawings(1)
            .unwrap()
            .iter()
            .any(|i| (i.drawing.width - 3.).abs() < 0.01
                && (i.drawing.a[0] - moved.a[0]).abs() < 0.1)
    );
    for _ in 0..3 {
        e.undo().unwrap();
    }
    assert_eq!(e.bytes, before);
}
#[test]
fn writer_green_cell_and_table_can_be_selected_recoloured_and_moved_with_their_text() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let editor = if let Some(path) = std::env::var_os("PDFINATOR_REGRESSION_PDF") {
        Editor::open(std::path::Path::new(&path)).unwrap()
    } else {
        let d = pdfcraft_create::from_text("Tableau", "Sujet 2", (595., 842.), 10.).unwrap();
        let mut e =
            Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap();
        let b = e.blocks(0).unwrap().remove(0);
        e.move_block(0, 0, [195. - b.rect[0], 750. - b.rect[1]])
            .unwrap();
        let p = pdfcraft_model::pages(&e.doc)[0].clone();
        let old = p.dict.get(b"Contents").unwrap().clone();
        let s=e.doc.add(pdfcraft_cos::Object::Stream(pdfcraft_cos::Stream::flate(pdfcraft_cos::Dict::new(),
            b"q 0 0.1 595.2 841.8 re W* n 0.78 0.85 0.64 rg 15 747.2 371.3 16.2 re f* 386.3 747.2 187.5 16.2 re f* 0 g 15 700 558.8 0.6 re f* 15 763.4 558.8 0.6 re f* 15 747.2 558.8 0.6 re f* 15 700 0.6 63.4 re f* 573.2 700 0.6 63.4 re f* 386.3 700 0.6 63.4 re f* Q")));
        e.doc
            .update_dict(p.obj, |p| {
                p.set(
                    b"Contents".to_vec(),
                    pdfcraft_cos::Object::Array(vec![pdfcraft_cos::Object::Ref(s), old]),
                )
            })
            .unwrap();
        Editor::from_bytes(pdfcraft_cos::write_full(&e.doc, &Default::default()).unwrap()).unwrap()
    };
    let before = editor.bytes.clone();
    let text = (0..editor.info.pages.len())
        .map(|p| editor.text(p).unwrap().plain_text())
        .collect::<Vec<_>>();
    let green = editor
        .drawings(0)
        .unwrap()
        .into_iter()
        .find(|i| {
            i.drawing.kind == pdfnorris::drawing::Kind::FilledRectangle
                && (i.drawing.a[1] - 747.2).abs() < 0.1
                && i.drawing.a[0] < 20.
        })
        .expect("Green header cell must be editable");
    app.raster.document(editor.bytes.clone(), true, None);
    app.editor = Some(editor);
    app.set_workspace(&ctx, Workspace::Edit);
    app.fit = Fit::Manual;
    app.zoom = 0.8;
    app.thumbnails = false;
    app.page = 0;
    app.jump = Some(0);
    for _ in 0..4 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let screen = |app: &App, point: [f32; 2]| {
        let p = &app.editor.as_ref().unwrap().info.pages[0];
        let q = p.user_to_view(point[0], point[1]);
        Pos2::new(
            app.canvas.left() + ((app.canvas.width() - 18. - p.width * app.zoom) / 2.).max(0.)
                - app.scroll_offset.x
                + q[0] * app.zoom,
            app.canvas.top() - app.scroll_offset.y + q[1] * app.zoom,
        )
    };
    let click_green = |app: &mut App| {
        let at = screen(app, [50., 755.]);
        for pressed in [true, false] {
            input_frame(
                &ctx,
                app,
                vec![
                    egui::Event::PointerMoved(at),
                    pointer_button(at, egui::PointerButton::Primary, pressed),
                ],
            );
        }
    };
    click_green(&mut app);
    assert_eq!(app.drawing.selected.len(), 1);
    assert_eq!(
        app.drawing.selected[0].drawing.kind,
        pdfnorris::drawing::Kind::FilledRectangle
    );
    assert!(app.selected.is_none() && app.inline.is_none());
    click_named_control(&ctx, &mut app, "Bleu");
    let changed = &app.drawing.selected[0].drawing;
    assert!((changed.color[2] - 0.95).abs() < 1e-5);
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/28-case-coloree.pdf");
    app.editor.as_mut().unwrap().save(&path).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert!(
        reopened
            .drawings(0)
            .unwrap()
            .iter()
            .any(|i| i.drawing.kind == green.drawing.kind
                && (i.drawing.a[1] - green.drawing.a[1]).abs() < 0.1
                && (i.drawing.color[2] - 0.95).abs() < 1e-5)
    );
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    for _ in 0..4 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_green(&mut app);
    click_named_control(&ctx, &mut app, "Sélectionner le tableau");
    assert!(app.drawing.selected.len() >= 6);
    if std::env::var_os("PDFINATOR_REGRESSION_PDF").is_some() {
        assert_eq!(
            app.drawing.selected.len(),
            32,
            "Both green cells and all 30 border polygons must be included"
        );
    }
    let bounds = app
        .drawing
        .selected
        .iter()
        .flat_map(|i| [i.drawing.at(0., 0.), i.drawing.at(1., 1.)])
        .fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |r, p| {
                [
                    r[0].min(p[0]),
                    r[1].min(p[1]),
                    r[2].max(p[0]),
                    r[3].max(p[1]),
                ]
            },
        );
    let old_blocks = app.editor.as_ref().unwrap().blocks(0).unwrap();
    let contained = old_blocks
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            b.rect[0] >= bounds[0] - 1.
                && b.rect[1] >= bounds[1] - 1.
                && b.rect[2] <= bounds[2] + 1.
                && b.rect[3] <= bounds[3] + 1.
        })
        .map(|(i, b)| (i, b.rect))
        .collect::<Vec<_>>();
    assert!(!contained.is_empty(), "The table text must be included");
    let start = screen(&app, [50., 755.]);
    drag_pointer(&ctx, &mut app, start, start + Vec2::new(4., 8.));
    let e = app.editor.as_ref().unwrap();
    let after = e.blocks(0).unwrap();
    for (i, r) in &contained {
        assert!(
            (after[*i].rect[0] - r[0] - 5.).abs() < 0.1
                && (after[*i].rect[1] - r[1] + 10.).abs() < 0.1,
            "{r:?} -> {:?}, error {:?}",
            after[*i].rect,
            app.message
        );
    }
    assert_eq!(
        (0..e.info.pages.len())
            .map(|p| e.text(p).unwrap().plain_text())
            .collect::<Vec<_>>(),
        text
    );
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/28-tableau-deplace.pdf");
    app.editor.as_mut().unwrap().save(&path).unwrap();
    let reopened = Editor::open(&path).unwrap();
    for (i, r) in &contained {
        assert!((reopened.blocks(0).unwrap()[*i].rect[0] - r[0] - 5.).abs() < 0.1);
    }
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    for _ in 0..4 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_green(&mut app);
    click_named_control(&ctx, &mut app, "Sélectionner le tableau");
    click_named_control(&ctx, &mut app, "Supprimer le tableau");
    let e = app.editor.as_ref().unwrap();
    assert!(
        !e.blocks(0)
            .unwrap()
            .iter()
            .any(|b| b.rect[0] >= bounds[0] - 1.
                && b.rect[1] >= bounds[1] - 1.
                && b.rect[2] <= bounds[2] + 1.
                && b.rect[3] <= bounds[3] + 1.)
    );
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test-output/28-tableau-supprime.pdf");
    app.editor.as_mut().unwrap().save(&path).unwrap();
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}

#[test]
fn highlighter_uses_a_text_cursor_only_on_the_pdf_page() {
    let (ctx, mut app) = setup();
    app.set_tool(&ctx, Tool::Highlight);
    let inside = app.canvas.center();
    let outside = Pos2::new(app.canvas.left() + 1., app.canvas.top() + 3.);
    for (pos, expected) in [
        (inside, egui::CursorIcon::Text),
        (outside, egui::CursorIcon::Default),
    ] {
        for _ in 0..2 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events: vec![egui::Event::PointerMoved(pos)],
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            assert_eq!(out.platform_output.cursor_icon, expected);
        }
    }
    app.set_tool(&ctx, Tool::Select);
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(inside)],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Default);
    out.textures_delta.clear();
}

fn click_named_control(ctx: &egui::Context, app: &mut App, label: &str) {
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    let bounds = nodes
        .iter()
        .find(|(_, n)| n.label() == Some(label))
        .unwrap_or_else(|| {
            panic!(
                "Missing control {label}; labels: {:?}",
                nodes
                    .iter()
                    .filter_map(|(_, n)| n.label())
                    .collect::<Vec<_>>()
            )
        })
        .1
        .bounds()
        .unwrap();
    let pos = Pos2::new(
        (bounds.x0 + bounds.x1) as f32 / 2.,
        (bounds.y0 + bounds.y1) as f32 / 2.,
    );
    for pressed in [true, false] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
    }
}

#[test]
fn drawing_palette_and_preset_menus_edit_the_selected_line_and_undo_exactly() {
    use pdfnorris::drawing::{Drawing, Kind, StrokeStyle};
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Draw);
    let e = app.editor.as_mut().unwrap();
    let p = e.info.pages[0].clone();
    e.add_drawing(
        0,
        Drawing::from_view(
            &p,
            Kind::Line,
            [80., 250.],
            [400., 250.],
            1.5,
            [0.; 3],
            1,
            1,
        ),
    )
    .unwrap();
    app.drawing.selected = e.drawings(0).unwrap();
    app.drawing.page = 0;
    let before = e.bytes.clone();
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    assert!(app.right_rect.right() <= ctx.content_rect().right());
    assert!(
        !out.platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, n)| n
                .label()
                .is_some_and(|s| s.starts_with("Choisissez une forme")))
    );
    click_named_control(&ctx, &mut app, "Rouge");
    let color = app.editor.as_ref().unwrap().drawings(0).unwrap()[0]
        .drawing
        .color;
    assert!(
        color
            .iter()
            .zip([0.8, 0.06, 0.04])
            .all(|(actual, expected)| (*actual - expected).abs() < 0.00001)
    );
    click_named_control(&ctx, &mut app, "Choisir une épaisseur");
    click_named_control(&ctx, &mut app, "3 pt");
    assert!(
        (app.editor.as_ref().unwrap().drawings(0).unwrap()[0]
            .drawing
            .view_width(&p)
            - 3.)
            .abs()
            < 0.01
    );
    click_named_control(&ctx, &mut app, "Choisir un type de trait");
    click_named_control(&ctx, &mut app, "Pointillés");
    let e = app.editor.as_ref().unwrap();
    assert_eq!(e.drawings(0).unwrap()[0].drawing.style, StrokeStyle::Dotted);
    let reopened = Editor::from_bytes((*e.bytes).clone()).unwrap();
    assert_eq!(
        reopened.drawings(0).unwrap()[0].drawing.style,
        StrokeStyle::Dotted
    );
    for _ in 0..3 {
        app.undo_redo(false);
    }
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}

#[test]
fn blank_page_button_is_beside_drawing_and_opens_the_new_page_without_changing_workspace() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    let bounds = |label| {
        nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap()
            .1
            .bounds()
            .unwrap()
    };
    let drawing = bounds("Dessin");
    let blank = bounds("Ajouter une page blanche");
    assert_eq!(drawing.y0, blank.y0);
    assert!(blank.x0 > drawing.x0);
    click_named_control(&ctx, &mut app, "Ajouter une page blanche");
    for _ in 0..90 {
        let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
        out.textures_delta.clear();
        if app.page == 1 {
            break;
        }
    }
    assert!(app.workspace == Workspace::Edit);
    assert_eq!(app.page, 1);
    let e = app.editor.as_ref().unwrap();
    assert_eq!(e.info.pages.len(), 2);
    assert!(e.text(1).unwrap().plain_text().trim().is_empty());
    app.undo_redo(false);
    assert_eq!(app.page, 0);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}

#[test]
fn changing_colour_of_several_tables_does_not_change_their_row_or_column_counts() {
    use pdfnorris::drawing::{Drawing, Kind};
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Draw);
    let e = app.editor.as_mut().unwrap();
    let p = e.info.pages[0].clone();
    for (x, rows, columns) in [(60., 3, 5), (300., 2, 4)] {
        e.add_drawing(
            0,
            Drawing::from_view(
                &p,
                Kind::Table,
                [x, 250.],
                [x + 180., 400.],
                1.5,
                [0.; 3],
                rows,
                columns,
            ),
        )
        .unwrap();
    }
    app.drawing.selected = e.drawings(0).unwrap();
    app.drawing.page = 0;
    click_named_control(&ctx, &mut app, "Bleu");
    let items = app.editor.as_ref().unwrap().drawings(0).unwrap();
    assert_eq!(
        items
            .iter()
            .map(|i| (i.drawing.rows, i.drawing.columns))
            .collect::<Vec<_>>(),
        [(3, 5), (2, 4)]
    );
    assert!(
        items
            .iter()
            .all(|i| (i.drawing.color[2] - 0.95).abs() < 0.00001)
    );
}

#[test]
fn drawing_tool_creates_a_vector_line_and_dragging_its_end_changes_length_without_a_copy() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Draw);
    app.fit = Fit::Manual;
    app.zoom = 0.6;
    app.drawing.mode = Some(pdfnorris::drawing::Kind::Line);
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let origin = Pos2::new(
        app.canvas.left() + ((app.canvas.width() - 18. - 595. * app.zoom) / 2.).max(0.)
            - app.scroll_offset.x,
        app.canvas.top(),
    );
    let start = origin + Vec2::new(80., 340.) * app.zoom;
    let end = origin + Vec2::new(330., 340.) * app.zoom;
    let drag = |app: &mut App, a: Pos2, b: Pos2| {
        for events in [
            vec![
                egui::Event::PointerMoved(a),
                egui::Event::PointerButton {
                    pos: a,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![egui::Event::PointerMoved(b)],
            vec![egui::Event::PointerButton {
                pos: b,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        ] {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
        }
    };
    drag(&mut app, start, end);
    let items = app.editor.as_ref().unwrap().drawings(0).unwrap();
    assert_eq!(items.len(), 1, "{:?}", app.message);
    let original = items[0].drawing.clone();
    assert!((original.u[0].hypot(original.u[1]) - 250.).abs() < 1.);
    for _ in 0..100 {
        if app.drawing.drag.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
        out.textures_delta.clear();
    }
    assert!(app.drawing.drag.is_none());
    drag(&mut app, end, end + Vec2::new(60., 0.));
    let items = app.editor.as_ref().unwrap().drawings(0).unwrap();
    assert_eq!(items.len(), 1);
    assert!((items[0].drawing.u[0].hypot(items[0].drawing.u[1]) - 350.).abs() < 1.);
    app.undo_redo(false);
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}

#[test]
fn hand_cursor_is_limited_to_the_sheet_and_returns_to_an_arrow_in_the_margin() {
    let (ctx, mut app) = setup();
    for (workspace, tool) in [(Workspace::Read, Tool::Hand), (Workspace::Edit, Tool::Hand)] {
        app.set_workspace(&ctx, workspace);
        app.set_tool(&ctx, tool);
        for (pos, pressed, cursor) in [
            (app.canvas.center(), false, egui::CursorIcon::Grab),
            (app.canvas.center(), true, egui::CursorIcon::Grabbing),
            (
                app.canvas.min + Vec2::new(1., 3.),
                true,
                egui::CursorIcon::Default,
            ),
            (
                app.canvas.min + Vec2::new(1., 3.),
                false,
                egui::CursorIcon::Default,
            ),
        ] {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events: vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            let expected = if tool == Tool::Move
                && matches!(cursor, egui::CursorIcon::Grab | egui::CursorIcon::Grabbing)
            {
                egui::CursorIcon::Move
            } else {
                cursor
            };
            assert_eq!(out.platform_output.cursor_icon, expected);
            if matches!(
                expected,
                egui::CursorIcon::Grab | egui::CursorIcon::Grabbing
            ) {
                let bitmap = out.platform_output.cursor_image.as_ref().unwrap();
                assert_eq!(bitmap.size, [20, 20]);
                assert_eq!(bitmap.hotspot, [10, 7]);
                assert_eq!(bitmap.rgba[3], 0);
            } else {
                assert!(out.platform_output.cursor_image.is_none());
            }
        }
    }
}

#[test]
fn title_bar_double_click_toggles_the_native_maximized_state() {
    for maximized in [false, true] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
        out.textures_delta.clear();
        let b = out
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Barre de titre"))
            .unwrap()
            .1
            .bounds()
            .unwrap();
        let pos = Pos2::new((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.);
        let mut changed = false;
        for (index, pressed) in [true, false, true, false].into_iter().enumerate() {
            let mut input = egui::RawInput {
                time: Some(1. + index as f64 * 0.08),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
                ..Default::default()
            };
            input
                .viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .maximized = Some(maximized);
            let mut out = ctx.run_ui(input, |ui| app.frame_ui(ui));
            out.textures_delta.clear();
            changed |= out
                .viewport_output
                .values()
                .flat_map(|v| v.commands.iter())
                .any(|cmd| matches!(cmd,egui::ViewportCommand::Maximized(v) if *v!=maximized));
        }
        assert!(
            changed,
            "No native maximise/restore command for maximized={maximized}"
        );
    }
}

#[test]
fn document_tabs_drag_sideways_without_exchanging_contents_or_histories() {
    let (ctx, mut app) = setup();
    app.editor.as_mut().unwrap().path = Some(PathBuf::from("A.pdf"));
    app.zoom = 1.3;
    app.editor
        .as_mut()
        .unwrap()
        .rewrite(0, 0, Some("Modification dans A."), &Default::default())
        .unwrap();
    let a_bytes = app.editor.as_ref().unwrap().bytes.clone();
    for label in ["B", "C"] {
        let d = pdfcraft_create::from_text(label, &format!("Document {label}."), (595., 842.), 14.)
            .unwrap();
        let mut e =
            Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap();
        e.path = Some(PathBuf::from(format!("{label}.pdf")));
        app.insert_document(e);
    }
    let c_bytes = app.editor.as_ref().unwrap().bytes.clone();
    ctx.enable_accesskit();
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    let point = |name: &str, right: bool| {
        let b = nodes
            .iter()
            .find(|(_, n)| n.label().is_some_and(|s| s.starts_with(name)))
            .unwrap()
            .1
            .bounds()
            .unwrap();
        Pos2::new(
            if right {
                b.x1 as f32 - 2.
            } else {
                (b.x0 + b.x1) as f32 / 2.
            },
            (b.y0 + b.y1) as f32 / 2.,
        )
    };
    let start = point("A.pdf", false);
    let end = point("C.pdf", true);
    for events in [
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        vec![egui::Event::PointerMoved(end)],
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    ] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
    }
    assert_eq!(
        (0..3).map(|i| app.document_label(i)).collect::<Vec<_>>(),
        ["B.pdf", "C.pdf", "A.pdf"]
    );
    assert_eq!(app.editor.as_ref().unwrap().bytes, c_bytes);
    assert_eq!(app.active_document, 1);
    assert!(app.activate_document(2));
    assert_eq!(app.editor.as_ref().unwrap().bytes, a_bytes);
    assert!((app.zoom - 1.3).abs() < 0.01);
    assert!(app.editor.as_ref().unwrap().can_undo());
}

#[test]
fn block_clipboard_follows_tabs_pastes_editable_content_and_respects_read_mode() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    let selection = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, selection);
    app.inline.as_mut().unwrap().selection.draft = "Un bloc français corrigé.".into();
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Copy],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(
        app.copied_block.as_ref().unwrap().data.text,
        "Un bloc français corrigé."
    );
    let source = app.editor.as_ref().unwrap().bytes.clone();
    let blank = pdfcraft_create::blank(595., 842., 1).unwrap();
    app.insert_document(
        Editor::from_bytes(pdfcraft_cos::write_full(&blank, &Default::default()).unwrap()).unwrap(),
    );
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let paste = egui::Event::Paste("Un bloc français corrigé.".into());
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![paste.clone()],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    app.set_workspace(&ctx, Workspace::Edit);
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![paste],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    let e = app.editor.as_ref().unwrap();
    assert_eq!(
        e.text(0)
            .unwrap()
            .plain_text()
            .matches("Un bloc français corrigé")
            .count(),
        1
    );
    assert!(matches!(
        app.selected.as_ref().unwrap().target,
        Target::Block(_)
    ));
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    assert_eq!(app.page, 0);
    assert_eq!(app.page_destination, 1);
    app.undo_redo(true);
    assert!(app.activate_document(0));
    assert_eq!(app.editor.as_ref().unwrap().bytes, source);
}

#[test]
fn adding_pdf_files_from_pages_updates_thumbnails_and_can_be_undone() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Pages);
    let dir = tempfile::tempdir().unwrap();
    let mut paths = Vec::new();
    for (n, count) in [(1, 1), (2, 2)] {
        let path = dir.path().join(format!("ajout-{n}.pdf"));
        let d = pdfcraft_create::blank(420., 595., count).unwrap();
        std::fs::write(
            &path,
            pdfcraft_cos::write_full(&d, &Default::default()).unwrap(),
        )
        .unwrap();
        paths.push(path);
    }
    let before = app.editor.as_ref().unwrap().bytes.clone();
    app.append_pdf_paths(&paths);
    for _ in 0..1000 {
        input_frame(&ctx, &mut app, vec![]);
        if app.work.importing.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    assert!(app.message.is_none(), "{:?}", app.message);
    assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 4);
    assert_eq!(app.page, 1);
    ctx.enable_accesskit();
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let update = out.platform_output.accesskit_update.unwrap();
    for n in 1..=4 {
        assert!(
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label()
                    == Some(&format!("Page {n} · double-cliquer pour lire")))
        );
    }
    assert!(app.workspace == Workspace::Pages);
    app.undo_redo(false);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    assert_eq!(app.page, 0);
    assert_eq!(app.page_destination, 1);
    app.undo_redo(true);
    assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 4);
}

#[test]
fn rail_commands_fit_small_windows_and_pages_only_exposes_relevant_actions() {
    for height in [540., 720., 1080.] {
        for workspace in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
            let (ctx, mut app) = setup();
            ctx.enable_accesskit();
            app.set_workspace(&ctx, workspace);
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(760., height))),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            let update = out.platform_output.accesskit_update.as_ref().unwrap();
            let wanted = if workspace == Workspace::Pages {
                vec![
                    "Ouvrir · Ctrl+O",
                    "Enregistrer sous · Ctrl+Maj+S",
                    "Annuler · Ctrl+Z",
                    "Tourner à gauche · 90°",
                    "Tourner à droite · 90°",
                    "Avancer cette page",
                    "Reculer cette page",
                    "Appliquer cette position",
                    "Nouvelle position de la page",
                    "Ajouter des PDF à la fin · Ctrl+Maj+O",
                ]
            } else {
                vec![
                    "Ouvrir · Ctrl+O",
                    "Enregistrer sous · Ctrl+Maj+S",
                    "Page entière",
                    "Main · déplacer la vue",
                    if workspace == Workspace::Edit {
                        "Déplacer"
                    } else {
                        "Commentaire"
                    },
                ]
            };
            for label in wanted {
                let node = update
                    .nodes
                    .iter()
                    .map(|(_, n)| n)
                    .find(|n| n.label() == Some(label))
                    .unwrap_or_else(|| panic!("Missing {label}"));
                let bounds = node.bounds().unwrap();
                assert!(
                    bounds.y1 <= height as f64 && bounds.x1 <= 92.,
                    "{label}: {bounds:?} at height {height}"
                );
            }
            if workspace == Workspace::Edit {
                for label in ["Dessin", "Ajouter une page blanche"] {
                    let bounds = update
                        .nodes
                        .iter()
                        .find(|(_, n)| n.label() == Some(label))
                        .unwrap()
                        .1
                        .bounds()
                        .unwrap();
                    assert!(
                        bounds.y1 <= height as f64 && bounds.x1 <= 92.,
                        "{label}: {bounds:?}"
                    );
                }
            }
            if workspace != Workspace::Pages {
                let bounds = |label| {
                    update
                        .nodes
                        .iter()
                        .find(|(_, n)| n.label() == Some(label))
                        .unwrap()
                        .1
                        .bounds()
                        .unwrap()
                };
                let select = bounds("Sélectionner");
                let hand = bounds("Main · déplacer la vue");
                assert_eq!(select.y0, hand.y0);
                assert!(select.x1 <= hand.x0, "Main must be beside Select");
            }
            if workspace == Workspace::Pages {
                for label in [
                    "Augmenter le zoom",
                    "Rechercher · Ctrl+F",
                    "Imprimer · Ctrl+P",
                    "Afficher les miniatures",
                    "Lire cette page · Entrée",
                ] {
                    assert!(
                        !update.nodes.iter().any(|(_, n)| n.label() == Some(label)),
                        "Useless in Pages: {label}"
                    );
                }
                assert_eq!(app.right_rect, Rect::NOTHING);
            }
            assert!(!update.nodes.iter().any(|(_, n)| {
                n.label()
                    .is_some_and(|s| s.contains("Glissez une vignette"))
            }));
            out.textures_delta.clear();
        }
    }
}

#[test]
fn dismissing_search_removes_only_temporary_highlights() {
    for action in 0..5 {
        let (ctx, mut app) = setup();
        let text = app.editor.as_ref().unwrap().text(0).unwrap();
        app.editor
            .as_mut()
            .unwrap()
            .highlight(0, &text, 0..5)
            .unwrap();
        let before = app.editor.as_ref().unwrap().bytes.clone();
        let annotations = app.editor.as_ref().unwrap().info.annotations.len();
        app.query = "original".into();
        app.request_search(&ctx);
        let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
        out.textures_delta.clear();
        let yellow = Color32::from_rgba_unmultiplied(255, 210, 0, 95);
        assert!(!app.hits.is_empty());
        assert!(
            out.shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::epaint::Shape::Rect(r) if r.fill == yellow))
        );
        let mut events = Vec::new();
        match action {
            0 => app.close_search(),
            1 => {
                assert!(app.set_tool(&ctx, Tool::Select));
            }
            2 => {
                assert!(app.set_tool(&ctx, Tool::Hand));
            }
            3 => events.push(egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }),
            _ => {
                app.fit = Fit::Manual;
                app.zoom = 0.5;
                input_frame(&ctx, &mut app, vec![]);
                let pos = app.canvas.min + Vec2::new(3., 100.);
                events = vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: Modifiers::NONE,
                    },
                ];
            }
        }
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
        out.textures_delta.clear();
        assert!(
            !app.search && app.hits.is_empty(),
            "Dismiss action {action}"
        );
        assert!(
            !out.shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::epaint::Shape::Rect(r) if r.fill == yellow))
        );
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
        assert_eq!(
            app.editor.as_ref().unwrap().info.annotations.len(),
            annotations
        );
    }
}

#[test]
fn hand_pans_the_view_on_both_axes_without_editing_or_selecting_text() {
    for fullscreen in [false, true] {
        let (ctx, mut app) = setup();
        app.fit = Fit::Manual;
        // Leave room on both axes so the drag does not reach a scroll boundary.
        app.zoom = if fullscreen { 3. } else { 2. };
        app.thumbnails = false;
        app.scroll_offset = Vec2::new(150., 200.);
        if fullscreen {
            app.set_fullscreen(&ctx, true);
            assert!(app.tool == Tool::Hand);
        } else {
            assert!(app.set_tool(&ctx, Tool::Hand));
        }
        for _ in 0..2 {
            let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
            out.textures_delta.clear();
        }
        let before = app.editor.as_ref().unwrap().bytes.clone();
        let offset = app.scroll_offset;
        let start = app.canvas.center();
        let end = start - Vec2::new(70., 95.);
        for (stage, events) in [
            vec![
                egui::Event::PointerMoved(start),
                egui::Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![egui::Event::PointerMoved(end)],
            vec![egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        ]
        .into_iter()
        .enumerate()
        {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            if stage == 1 {
                assert!(
                    (app.scroll_offset.x - offset.x - 70.).abs() < 1.,
                    "Horizontal pan: {:?}",
                    app.scroll_offset
                );
                assert!(
                    (app.scroll_offset.y - offset.y - 95.).abs() < 1.,
                    "Vertical pan: {:?}",
                    app.scroll_offset
                );
                assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Grabbing);
            }
        }
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
        assert!(app.selected.is_none() && app.text_selection.is_none());
        assert!(!app.editor.as_ref().unwrap().can_undo());
    }
}

#[test]
fn edit_sidebar_drags_pages_before_and_after_without_changing_workspace() {
    for workspace in [Workspace::Read, Workspace::Edit] {
        for move_before in [false, true] {
            let (ctx, mut app) = setup();
            ctx.enable_accesskit();
            let mut d = pdfcraft_create::blank(595., 842., 3).unwrap();
            for page in 0..3 {
                pdfcraft_edit::add_content(
                    &mut d,
                    page,
                    &Content::Text(AddedText {
                        rect: [40., 700., 500., 740.],
                        text: format!("Contenu page {}", page + 1),
                        ..Default::default()
                    }),
                )
                .unwrap();
            }
            app.editor = Some(
                Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap())
                    .unwrap(),
            );
            app.raster = Default::default();
            app.set_workspace(&ctx, workspace);
            let source = if move_before { 2 } else { 0 };
            let texture = ctx.load_texture(
                "sidebar-source",
                egui::ColorImage::new([2, 2], vec![Color32::WHITE; 4]),
                Default::default(),
            );
            let texture_id = texture.id();
            app.raster.thumbs.insert(source, texture);
            let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
            out.textures_delta.clear();
            let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
            let bounds = |page: usize| {
                let label = format!("Lire la page {}", page + 1);
                let b = nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(&label))
                    .unwrap()
                    .1
                    .bounds()
                    .unwrap();
                Rect::from_min_max(
                    Pos2::new(b.x0 as f32, b.y0 as f32),
                    Pos2::new(b.x1 as f32, b.y1 as f32),
                )
            };
            let start = bounds(source).center();
            let target = bounds(if move_before { 0 } else { 1 });
            let end = Pos2::new(
                target.center().x,
                if move_before {
                    target.top() + 15.
                } else {
                    target.bottom() - 15.
                },
            );
            for (stage, events) in [
                vec![
                    egui::Event::PointerMoved(start),
                    egui::Event::PointerButton {
                        pos: start,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: Modifiers::NONE,
                    },
                ],
                vec![egui::Event::PointerMoved(end)],
                vec![egui::Event::PointerButton {
                    pos: end,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                }],
            ]
            .into_iter()
            .enumerate()
            {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| app.frame_ui(ui),
                );
                out.textures_delta.clear();
                if stage == 1 {
                    assert_eq!(app.page_drag, Some(source));
                    assert!(out.shapes.iter().any(|s| matches!(&s.shape,
                    egui::epaint::Shape::LineSegment { points, stroke }
                        if stroke.width == 4. && stroke.color == icons::ACCENT && points[0].y == points[1].y
                )), "Sidebar insertion line must be horizontal");
                    assert!(out.shapes.iter().any(|s| matches!(&s.shape,
                    egui::epaint::Shape::Mesh(m) if m.texture_id == texture_id && m.calc_bounds().right() > 197. && s.clip_rect.right() > 197.
                )), "Dragged thumbnail must remain visible beyond the narrow sidebar");
                    assert!(!app.editor.as_ref().unwrap().can_undo());
                }
            }
            assert!(app.workspace == workspace);
            assert_eq!(
                app.tool,
                if workspace == Workspace::Edit {
                    Tool::Edit
                } else {
                    Tool::Select
                }
            );
            assert!(app.page_drag.is_none());
            let e = app.editor.as_ref().unwrap();
            let expected = if move_before { [3, 1, 2] } else { [2, 1, 3] };
            let reopened = Editor::from_bytes((*e.bytes).clone()).unwrap();
            for (page, number) in expected.into_iter().enumerate() {
                assert!(
                    reopened
                        .text(page)
                        .unwrap()
                        .plain_text()
                        .contains(&format!("Contenu page {number}"))
                );
            }
            assert!(e.can_undo());
            let after = e.bytes.clone();
            app.undo_redo(false);
            assert!(
                app.editor
                    .as_ref()
                    .unwrap()
                    .text(0)
                    .unwrap()
                    .plain_text()
                    .contains("page 1")
            );
            app.undo_redo(true);
            assert_eq!(app.editor.as_ref().unwrap().bytes, after);
        }
    }
}

#[test]
fn print_dialog_fits_small_windows_with_long_printer_names_and_escape_closes_it() {
    for (width, height) in [(760., 540.), (1080., 720.)] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        let before = app.editor.as_ref().unwrap().bytes.clone();
        app.printing.open = true;
        app.printing.printers = vec![craft_print::Printer {
            name: format!(
                "HP Smart Tank 7000 series — {}",
                "Imprimante avec un très long nom ".repeat(8)
            ),
            default: true,
            two_sided: Some(true),
        }];
        for _ in 0..3 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
            for label in ["Imprimer", "Fermer"] {
                let node = nodes
                    .iter()
                    .map(|(_, n)| n)
                    .find(|n| n.label() == Some(label) && n.role() == egui::accesskit::Role::Button)
                    .unwrap();
                let b = node.bounds().unwrap();
                assert!(
                    b.x0 >= 0. && b.y0 >= 0. && b.x1 <= width as f64 && b.y1 <= height as f64,
                    "{label} is outside the window: {b:?}"
                );
            }
        }
        let rect = egui::containers::AreaState::load(&ctx, egui::Id::new("print-dialog"))
            .unwrap()
            .rect();
        assert!(
            rect.left() >= 0.
                && rect.top() >= 0.
                && rect.right() <= width
                && rect.bottom() <= height,
            "Oversized print dialog: {rect:?}"
        );
        assert_eq!(app.right_rect, Rect::NOTHING);
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        assert!(!app.printing.open && !app.printing.busy);
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    }
}

#[test]
fn switching_to_reading_commits_and_closes_text_properties() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.draft = "Correction conservée en lecture.".into();
    app.set_workspace(&ctx, Workspace::Read);
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    assert!(app.workspace == Workspace::Read && app.tool == Tool::Select);
    assert!(app.selected.is_none());
    assert!(app.inline.as_ref().is_none_or(|i| i.committed));
    assert!(app.right_rect == Rect::NOTHING);
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("conservée en lecture")
    );
}

#[test]
fn select_closes_and_commits_a_comment() {
    let (ctx, mut app) = setup();
    let index = app
        .editor
        .as_mut()
        .unwrap()
        .add_comment(0, [80., 700.], "Avant")
        .unwrap();
    app.tool = Tool::Comment;
    app.selected = app.selection_for(0, Target::Comment(index));
    app.selected.as_mut().unwrap().draft = "Commentaire conservé.".into();
    assert!(app.set_tool(&ctx, Tool::Select));
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    assert!(app.selected.is_none());
    assert!(app.right_rect == Rect::NOTHING);
    assert_eq!(
        app.editor.as_ref().unwrap().info.annotations[0]
            .contents
            .as_deref(),
        Some("Commentaire conservé.")
    );
}

#[test]
fn native_text_keeps_visible_breaks_on_blur_and_reopen() {
    check_visible_lines(false);
}
#[test]
fn mixed_styles_keep_visible_breaks_on_blur_and_reopen() {
    check_visible_lines(true);
}
fn check_visible_lines(mixed: bool) {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(
        b"BT /F1 14 Tf 72 700 Td (Simple text here) Tj ET",
    ));
    app.workspace = Workspace::Edit;
    app.tool = Tool::Edit;
    app.fit = Fit::Manual;
    app.zoom = 1.;
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    let draft = "Simple text here with more words\nSecond line";
    let inline = app.inline.as_mut().unwrap();
    inline.selection.draft = draft.into();
    if mixed {
        inline.selection.rich = vec![
            pdfnorris::rich::Span {
                range: 0..6,
                format: pdfnorris::rich::Format {
                    bold: Some(true),
                    size: Some(16.),
                    ..Default::default()
                },
            },
            pdfnorris::rich::Span {
                range: 17..32,
                format: pdfnorris::rich::Format {
                    color: Some([0., 0., 1.]),
                    ..Default::default()
                },
            },
        ];
    }
    inline.background.texture = Some(ctx.load_texture(
        "text-layout-test",
        egui::ColorImage::filled([1, 1], Color32::WHITE),
        Default::default(),
    ));
    for _ in 0..3 {
        ctx.run_ui(Default::default(), |ui| {
            inline.draw(
                ui,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(612., 792.)),
                1.,
            );
        })
        .textures_delta
        .clear();
    }
    let visible = app.inline.as_ref().unwrap().displayed_lines(draft).unwrap();
    assert!(visible.lines().count() > 2);
    assert_eq!(
        visible.split_whitespace().collect::<Vec<_>>(),
        draft.split_whitespace().collect::<Vec<_>>()
    );
    assert!(app.finish_text(), "{:?}", app.message);
    let editor = app.editor.as_mut().unwrap();
    let reopened = Editor::from_bytes(editor.bytes.as_ref().clone()).unwrap();
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    if mixed {
        assert!(lines.iter().any(|r| r.bold && (r.size - 16.).abs() < 0.01));
        assert!(lines.iter().any(|r| r.color == [0., 0., 1.]));
    }
    // A font or colour switch splits the PDF operators on the same baseline.
    let rows = lines
        .chunk_by(|a, b| (a.baseline()[1] - b.baseline()[1]).abs() < 0.01)
        .map(|runs| {
            runs.iter()
                .map(|r| r.text.trim())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>();
    assert_eq!(rows, visible.lines().map(str::trim).collect::<Vec<_>>());
}

#[test]
fn gray_background_click_commits_and_deselects_in_edit_mode() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.tool = Tool::Edit;
    app.fit = Fit::Manual;
    app.zoom = 0.5;
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.draft = "Correction par clic sur le gris.".into();
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let pos = Pos2::new(app.canvas.left() + 4., app.canvas.center().y);
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert!(app.selected.is_none());
    assert!(app.inline.as_ref().is_none_or(|i| i.committed));
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("clic sur le gris")
    );
}

#[test]
fn failed_commit_does_not_discard_the_editor_during_mode_change() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.draft = "Impossible : \u{10ffff}".into();
    let before = app.editor.as_ref().unwrap().bytes.clone();
    app.set_workspace(&ctx, Workspace::Read);
    assert!(app.workspace == Workspace::Edit);
    assert!(app.selected.is_some());
    assert!(!app.inline.as_ref().unwrap().committed);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}

#[test]
fn move_tool_drags_a_text_body_without_opening_text_properties() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.set_tool(&ctx, Tool::Move);
    app.fit = Fit::Manual;
    app.zoom = 0.8;
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let original = app.editor.as_ref().unwrap().blocks(0).unwrap()[0].rect;
    let p = &app.editor.as_ref().unwrap().info.pages[0];
    let local = app.selection_for(0, Target::Block(0)).unwrap().view_rect(p);
    let start = Pos2::new(
        app.canvas.center().x - 9. + (local.center().x - p.width / 2.) * app.zoom,
        app.canvas.top() + local.center().y * app.zoom,
    );
    let end = start + Vec2::new(32., 16.);
    let mut saw_text = false;
    for events in [
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        vec![egui::Event::PointerMoved(end)],
        vec![],
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    ] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Move);
        if let Some(drag) = app.drag.as_ref().filter(|d| !d.committed) {
            assert!((drag.source.size() - drag.current.size()).length() < 0.001);
            let preview = drag.text_preview.as_ref().unwrap();
            assert!(!preview.reflow);
            if preview.background.texture.is_none() {
                for _ in 0..100 {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
                    out.textures_delta.clear();
                    if app
                        .drag
                        .as_ref()
                        .unwrap()
                        .text_preview
                        .as_ref()
                        .unwrap()
                        .background
                        .texture
                        .is_some()
                    {
                        break;
                    }
                }
            }
            saw_text |= out.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(t) if t.galley.text().contains("original")));
        }
    }
    assert!(
        saw_text,
        "the moving preview must contain actual text glyphs"
    );
    let e = app.editor.as_ref().unwrap();
    let moved = e.blocks(0).unwrap()[0].rect;
    assert!(
        (moved[0] - original[0] - 40.).abs() < 0.1,
        "{original:?} -> {moved:?}"
    );
    assert!((moved[1] - original[1] + 20.).abs() < 0.1);
    assert_eq!(
        e.text(0).unwrap().plain_text().matches("original").count(),
        1
    );
    assert!(app.right_rect == Rect::NOTHING);
}

#[test]
fn font_menu_contains_named_local_faces_and_embeds_the_chosen_face() {
    let (ctx, mut app) = setup();
    app.fonts = typography::FontBook::discover();
    assert!(app.fonts.entries.len() > 10);
    let font = app
        .fonts
        .entries
        .iter()
        .find(|f| f.name == "Arial")
        .unwrap()
        .clone();
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.selected = Some(s.clone());
    app.begin_text(&ctx, s);
    app.choose_font(&ctx, font);
    assert!(app.finish_text(), "{:?}", app.message);
    let e = app.editor.as_ref().unwrap();
    let data = e.text_formatting(0, 0).unwrap();
    assert_eq!(data.spans[0].format.font_name.as_deref(), Some("Arial"));
    assert!(
        pdfcraft_edit::text_lines(&e.doc, 0)
            .unwrap()
            .iter()
            .all(|l| l.base_font.contains("Arial"))
    );
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-output/16-police-arial.pdf");
    app.editor.as_mut().unwrap().save(&path).unwrap();
    let e = Editor::open(&path).unwrap();
    assert!(e.text(0).unwrap().plain_text().contains("à corriger"));
    assert_eq!(
        e.text_formatting(0, 0).unwrap().spans[0]
            .format
            .font_name
            .as_deref(),
        Some("Arial")
    );
}

#[test]
fn font_can_be_chosen_before_typing_new_text() {
    let (ctx, mut app) = setup();
    let s = Selection::text(
        0,
        Target::New,
        [80., 500., 340., 530.],
        String::new(),
        14.,
        [0.; 3],
        false,
    );
    app.selected = Some(s.clone());
    app.begin_text(&ctx, s);
    app.fonts = typography::FontBook::discover();
    let font = app
        .fonts
        .entries
        .iter()
        .find(|f| f.name == "Arial")
        .unwrap()
        .clone();
    app.choose_font(&ctx, font);
    assert_eq!(
        app.caret_format(&app.inline.as_ref().unwrap().selection)
            .font_name
            .as_deref(),
        Some("Arial")
    );
    app.inline.as_mut().unwrap().selection.draft = "Une nouvelle phrase, à côté.".into();
    assert!(app.finish_text(), "{:?}", app.message);
    let e = app.editor.as_ref().unwrap();
    assert_eq!(
        e.text(0).unwrap().plain_text().matches("nouvelle").count(),
        1
    );
    assert!(
        pdfcraft_edit::text_lines(&e.doc, 0)
            .unwrap()
            .iter()
            .any(|l| l.text.contains("nouvelle") && l.base_font.contains("Arial"))
    );
}

#[test]
fn font_size_menu_formats_the_selection_or_whole_block_and_accepts_a_custom_french_value() {
    use egui::text::{CCursor, CCursorRange};
    for whole_block in [false, true] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.set_workspace(&ctx, Workspace::Edit);
        app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
        for _ in 0..200 {
            input_frame(&ctx, &mut app, vec![]);
            if app
                .inline
                .as_ref()
                .is_some_and(|i| i.screen.is_positive() && !i.focus)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let id = egui::Id::new("direct-text");
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
        state.cursor.set_char_range(Some(if whole_block {
            CCursorRange::one(CCursor::new(5))
        } else {
            CCursorRange::two(CCursor::new(0), CCursor::new(5))
        }));
        state.store(&ctx, id);
        ctx.memory_mut(|m| m.request_focus(id));
        input_frame(&ctx, &mut app, vec![]);
        let text = app.inline.as_ref().unwrap().selection.draft.clone();
        click_named_control(&ctx, &mut app, "Choisir une taille de police");
        click_named_control(&ctx, &mut app, "18 pt");
        input_frame(&ctx, &mut app, vec![]);
        assert!(
            ctx.memory(|m| m.has_focus(id)),
            "Preset choice must return to the text caret"
        );
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(
            app.inline.as_ref().unwrap().selection.text_range,
            if whole_block { None } else { Some(0..5) },
            "Choosing a size must preserve the character selection for another change"
        );
        let range = if whole_block { 0..text.len() } else { 0..5 };
        let selection = &app.inline.as_ref().unwrap().selection;
        assert!(
            selection
                .rich
                .iter()
                .any(|s| s.range == range && s.format.size == Some(18.))
        );
        click_named_control(&ctx, &mut app, "Choisir une taille de police");
        click_named_control(&ctx, &mut app, "Autre taille de police");
        input_frame(&ctx, &mut app, vec![]);
        assert!(
            egui::Popup::is_any_open(&ctx),
            "Custom input must keep the menu open"
        );
        assert!(
            !ctx.memory(|m| m.has_focus(id)),
            "Custom input must retain its own focus"
        );
        input_frame(&ctx, &mut app, vec![egui::Event::Text("13,5".into())]);
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        for _ in 0..2 {
            input_frame(&ctx, &mut app, vec![]);
        }
        assert!(ctx.memory(|m| m.has_focus(id)));
        assert!(!egui::Popup::is_any_open(&ctx));
        let selection = &app.inline.as_ref().unwrap().selection;
        assert_eq!(
            selection.draft, text,
            "Typing a size must not write into the document"
        );
        assert!(
            selection
                .rich
                .iter()
                .any(|s| s.range == range && s.format.size == Some(13.5)),
            "{:?}",
            selection.rich
        );
        assert!(app.finish_text(), "{:?}", app.message);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "test-output/35-taille-{}.pdf",
            if whole_block { "bloc" } else { "selection" }
        ));
        app.editor.as_mut().unwrap().save(&path).unwrap();
        let reopened = Editor::open(&path).unwrap();
        assert_eq!(reopened.text(0).unwrap().plain_text().trim(), text);
        assert!(
            reopened
                .text_formatting(0, 0)
                .unwrap()
                .spans
                .iter()
                .any(|s| s.range == range && s.format.size == Some(13.5))
        );
    }
}

#[test]
fn simplified_text_panel_bullets_and_spacing_preserve_selection_and_save() {
    use egui::text::{CCursor, CCursorRange};
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    let mut s = app.selection_for(0, Target::Block(0)).unwrap();
    s.draft = "Premier élément\nDeuxième élément\nTroisième élément".into();
    s.rect[1] -= 100.;
    app.begin_text(&ctx, s);
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app
            .inline
            .as_ref()
            .is_some_and(|i| i.screen.is_positive() && !i.focus)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let out = input_frame(&ctx, &mut app, vec![]);
    let labels: Vec<_> = out
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .filter_map(|(_, n)| n.label())
        .collect();
    for removed in [
        "Texte",
        "Bloc entier",
        "Texte sélectionné",
        "Valider",
        "Choisir un fichier de police…",
    ] {
        assert!(!labels.contains(&removed), "{removed}: {labels:?}");
    }
    let id = egui::Id::new("direct-text");
    let text = app.inline.as_ref().unwrap().selection.draft.clone();
    let start = text.find("Deuxième").unwrap();
    let a = text[..start].chars().count();
    let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
    state.cursor.set_char_range(Some(CCursorRange::two(
        CCursor::new(a),
        CCursor::new(a + 7),
    )));
    state.store(&ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
    input_frame(&ctx, &mut app, vec![]);
    click_named_control(&ctx, &mut app, "Puces");
    input_frame(&ctx, &mut app, vec![]);
    let s = &app.inline.as_ref().unwrap().selection;
    assert_eq!(
        s.draft,
        "Premier élément\n• Deuxième élément\nTroisième élément"
    );
    assert_eq!(&s.draft[s.text_range.clone().unwrap()], "Deuxièm");
    click_named_control(&ctx, &mut app, "Puces");
    input_frame(&ctx, &mut app, vec![]);
    assert_eq!(app.inline.as_ref().unwrap().selection.draft, text);
    click_named_control(&ctx, &mut app, "Puces");
    click_named_control(&ctx, &mut app, "Choisir un interligne");
    click_named_control(&ctx, &mut app, "2 ×");
    input_frame(&ctx, &mut app, vec![]);
    assert!(ctx.memory(|m| m.has_focus(id)));
    assert_eq!(
        app.inline.as_ref().unwrap().selection.line_spacing,
        Some(2.)
    );
    let mut baselines = Vec::new();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let inline = app.inline.as_ref().unwrap();
        let galley = inline
            .layout(ui, &inline.selection.draft, 1., 450.)
            .unwrap();
        baselines = galley
            .rows
            .iter()
            .map(|r| r.pos.y + r.row.glyphs[0].pos.y)
            .collect();
    });
    output.textures_delta.clear();
    assert_eq!(baselines.len(), 3);
    assert!(
        baselines
            .windows(2)
            .all(|v| ((v[1] - v[0]) - 28.).abs() < 0.1),
        "{baselines:?}"
    );
    click_named_control(&ctx, &mut app, "Choisir un interligne");
    click_named_control(&ctx, &mut app, "Autre interligne");
    input_frame(&ctx, &mut app, vec![egui::Event::Text("1,75".into())]);
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    input_frame(&ctx, &mut app, vec![]);
    assert_eq!(
        app.inline.as_ref().unwrap().selection.line_spacing,
        Some(1.75)
    );
    assert!(app.finish_text(), "{:?}", app.message);
    let e = app.editor.as_mut().unwrap();
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/36-puces-interface.pdf");
    e.save(&path).unwrap();
    let e = Editor::open(&path).unwrap();
    assert_eq!(e.text_formatting(0, 0).unwrap().line_spacing, Some(1.75));
    assert_eq!(e.text(0).unwrap().plain_text().matches('•').count(), 1);
}

#[test]
fn word_export_is_beside_search_in_read_and_edit_and_uses_an_immutable_snapshot() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    for mode in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
        app.set_workspace(&ctx, mode);
        let out = input_frame(&ctx, &mut app, vec![]);
        let count = out
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .filter(|(_, n)| n.label() == Some("Exporter en DOCX ou ODT"))
            .count();
        assert_eq!(count, usize::from(mode != Workspace::Pages));
        if mode != Workspace::Pages {
            let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
            let bounds = |label| {
                nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(label))
                    .unwrap()
                    .1
                    .bounds()
                    .unwrap()
            };
            let search = bounds("Rechercher · Ctrl+F");
            let export = bounds("Exporter en DOCX ou ODT");
            assert!((search.y0 - export.y0).abs() < 1.);
            assert!(export.x0 >= search.x1);
        }
    }
    let original = app.editor.as_ref().unwrap().bytes.clone();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test-output/38-export interface.docx");
    app.start_word_export(&ctx, path.clone());
    for _ in 0..1000 {
        app.poll_word_export(&ctx);
        if app.word_export.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(app.word_export.is_none());
    assert!(
        app.message
            .as_deref()
            .unwrap_or_default()
            .starts_with("Document créé"),
        "{:?}",
        app.message
    );
    assert!(std::fs::read(path).unwrap().starts_with(b"PK"));
    assert_eq!(app.editor.as_ref().unwrap().bytes, original);
}

#[test]
fn selected_characters_and_whole_block_formatting_are_distinct() {
    let (ctx, mut app) = setup();
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.selected = Some(s.clone());
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.text_range = Some(0..5);
    app.apply_format(
        &ctx,
        pdfnorris::rich::Format {
            color: Some([0.8, 0.1, 0.2]),
            ..Default::default()
        },
        None,
    );
    let i = app.inline.as_mut().unwrap();
    assert_eq!(i.selection.rich[0].range, 0..5);
    i.selection.scope_all = true;
    app.apply_format(
        &ctx,
        pdfnorris::rich::Format {
            underline: Some(true),
            ..Default::default()
        },
        None,
    );
    assert!(app.finish_text(), "{:?}", app.message);
    let e = app.editor.as_ref().unwrap();
    let data = e.text_formatting(0, 0).unwrap();
    assert!(data.spans.iter().all(|s| s.format.underline == Some(true)));
    assert_eq!(
        data.spans
            .iter()
            .find(|s| s.format.color.is_some())
            .unwrap()
            .range,
        0..5
    );
    assert_eq!(
        e.text(0).unwrap().plain_text().matches("corriger").count(),
        1
    );
}

fn mixed_type_fixture() -> Editor {
    native_type_fixture(
        b"BT /F1 14 Tf 72 700 Td (Heading) Tj ET
          BT /F2 12 Tf 0.1 0.2 0.3 rg 72 678 Td (Measure the volume of this container) Tj ET
          BT /F2 12 Tf 72 664 Td (in litres.) Tj ET",
    )
}

#[test]
fn native_bullet_preview_aligns_with_the_continuation() {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(b"BT /F1 12 Tf 50 500 Td (\\267) Tj ET BT /F2 12 Tf 68 500 Td (Le nombre choisi) Tj 0 -15 Td (est positif.) Tj ET"));
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    input_frame(&ctx, &mut app, vec![]);
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let inline = app.inline.as_ref().unwrap();
        let g = inline
            .layout(ui, &inline.selection.draft, 1., 450.)
            .unwrap();
        assert_eq!(g.rows.len(), 2);
        let x = g.rows[0]
            .row
            .glyphs
            .iter()
            .find(|c| c.chr == 'L')
            .unwrap()
            .pos
            .x
            + g.rows[0].pos.x;
        let y = g.rows[1].row.glyphs[0].pos.x + g.rows[1].pos.x;
        assert!((x - y).abs() < 2., "origins {x}, {y}");
    });
    output.textures_delta.clear();
}

fn native_type_fixture(content: &[u8]) -> Editor {
    use pdfcraft_cos::{Dict, Object, Stream};
    let mut doc = pdfcraft_create::blank(595., 842., 1).unwrap();
    let page = pdfcraft_model::pages(&doc)[0].obj;
    let mut fonts = Dict::new();
    for (resource, face) in [(b"F1", "Helvetica-Bold"), (b"F2", "Times-Roman")] {
        let mut font = Dict::new();
        font.set(b"Type".to_vec(), Object::name("Font"));
        font.set(b"Subtype".to_vec(), Object::name("Type1"));
        font.set(b"BaseFont".to_vec(), Object::name(face));
        fonts.set(resource.to_vec(), Object::Ref(doc.add(font)));
    }
    let stream = doc.add(Stream::flate(Dict::new(), content));
    let mut resources = Dict::new();
    resources.set(b"Font".to_vec(), Object::Dict(fonts));
    doc.update_dict(page, |p| {
        p.set(b"Resources".to_vec(), Object::Dict(resources));
        p.set(b"Contents".to_vec(), Object::Ref(stream));
    })
    .unwrap();
    Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap()
}

#[test]
fn emptying_a_block_does_not_redirect_the_caret_to_its_neighbour() {
    let (ctx, mut app) = setup();
    app.install_opened(mixed_type_fixture());
    let mut next = Selection::text(
        0,
        Target::New,
        [72., 530., 270., 555.],
        "Independent".into(),
        12.,
        [0.; 3],
        false,
    );
    next.typing.bold = Some(true);
    app.commit_text_selection(&next).unwrap();
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.draft.clear();
    assert!(app.finish_text(), "{:?}", app.message);
    assert!(app.selected.is_none() && app.inline.is_none());
    let after = app.selection_for(0, Target::Block(0)).unwrap();
    assert_eq!(after.draft, "Independent");
    app.editor.as_mut().unwrap().undo().unwrap();
    assert!(
        app.selection_for(0, Target::Block(0))
            .unwrap()
            .draft
            .starts_with("Heading")
    );
}

#[test]
fn mixed_type_caret_and_reflow_follow_the_body_without_changing_the_heading() {
    let (ctx, mut app) = setup();
    app.install_opened(mixed_type_fixture());
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s.clone());
    assert_eq!(app.caret_format(&s).bold, Some(true));
    app.inline.as_mut().unwrap().cursor =
        Some(egui::text::CCursorRange::one(egui::text::CCursor::new(10)));
    let format = app.caret_format(&s);
    assert_eq!(format.bold, Some(false));
    assert_eq!(format.size, Some(12.));
    assert_eq!(format.font_name.as_deref(), Some("Times-Roman"));
    let inline = app.inline.as_mut().unwrap();
    let draft = s.draft.replace("this", "this large");
    assert!(
        inline
            .flowing_text(&draft)
            .ends_with("container in litres.")
    );
    let explicit = draft.replace("container\n", "container\n\n");
    assert_eq!(inline.flowing_text(&explicit), explicit);
    inline.selection.draft = draft;
    assert!(app.finish_text(), "{:?}", app.message);
    let e = app.editor.as_mut().unwrap();
    let lines = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
    assert!(lines[0].bold);
    assert_eq!(lines[0].baseline(), [72., 700.]);
    let body = lines.iter().find(|l| l.text.contains("large")).unwrap();
    assert_eq!(body.base_font, "Times-Roman");
    assert_eq!(body.size, 12.);
    assert_eq!(lines.last().unwrap().baseline()[1], 664.);
    e.undo().unwrap();
    assert!(!e.text(0).unwrap().plain_text().contains("large"));
    e.redo().unwrap();
    assert!(e.text(0).unwrap().plain_text().contains("large"));
}

#[test]
fn mixed_type_fallback_is_limited_to_the_missing_character_after_reopen() {
    let (ctx, mut app) = setup();
    app.install_opened(mixed_type_fixture());
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    let inline = app.inline.as_mut().unwrap();
    inline.selection.draft = inline.original.replace("litres.", "litres Ω.");
    assert!(app.finish_text(), "{:?}", app.message);
    let e = Editor::from_bytes(app.editor.as_ref().unwrap().bytes.as_ref().clone()).unwrap();
    let data = e.text_formatting(0, 0).unwrap();
    assert_eq!(data.spans.len(), 1);
    assert_eq!(&data.text[data.spans[0].range.clone()], "Ω");
    let lines = pdfcraft_edit::text_lines(&e.doc, 0).unwrap();
    let title = lines
        .iter()
        .find(|l| l.text.starts_with("Heading"))
        .unwrap();
    assert_eq!(title.base_font, "Helvetica-Bold");
    assert_eq!(title.size, 14.);
    assert_eq!(title.baseline(), [72., 700.]);
    let body = lines.iter().find(|l| l.text.contains("litres")).unwrap();
    assert_eq!(body.base_font, "Times-Roman");
    assert_eq!(body.baseline(), [72., 664.]);
    assert_eq!(body.size, 12.);
}

#[test]
fn mixed_type_new_frame_inherits_nearby_face_and_colour_only_in_its_column() {
    let (ctx, mut app) = setup();
    app.install_opened(mixed_type_fixture());
    for x in [450., 72.] {
        let s = Selection::text(
            0,
            Target::New,
            [x, 650., x + 120., 683.],
            String::new(),
            14.,
            [0.; 3],
            false,
        );
        app.begin_text(&ctx, s);
        let inline = app.inline.as_mut().unwrap();
        inline.match_nearby_text(app.editor.as_ref().unwrap());
        if x > 400. {
            assert_eq!(inline.selection.typing, Default::default());
            continue;
        }
        assert_eq!(inline.selection.typing.resource.as_deref(), Some("F2"));
        inline.selection.draft = "Addition".into();
        assert!(app.finish_text(), "{:?}", app.message);
        let e = app.editor.as_ref().unwrap();
        let re = Editor::from_bytes(e.bytes.as_ref().clone()).unwrap();
        let lines = pdfcraft_edit::text_lines(&re.doc, 0).unwrap();
        let new = lines.iter().find(|l| l.text == "Addition").unwrap();
        assert_eq!(new.base_font, "Times-Roman");
        assert_eq!(new.size, 12.);
        assert_eq!(new.color, [0.1, 0.2, 0.3]);
    }
}

#[test]
fn unsupported_source_glyph_uses_named_covering_font_without_blocking_message() {
    let (ctx, mut app) = setup();
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.selected = Some(s.clone());
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.draft = "Une correction : Ω, œ, l’été.".into();
    assert!(app.finish_text(), "{:?}", app.message);
    assert!(app.message.is_none(), "{:?}", app.message);
    let e = app.editor.as_ref().unwrap();
    let data = e.text_formatting(0, 0).unwrap();
    assert!(!data.font_name.is_empty());
    assert!(e.text(0).unwrap().plain_text().contains('Ω'));
    assert!(
        data.spans
            .iter()
            .any(|span| data.text[span.range.clone()].contains('Ω'))
    );
    assert!(
        data.spans
            .iter()
            .all(|span| span.range.start >= "Une correction : ".len())
    );
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-output/17-police-adaptee.pdf");
    app.editor.as_mut().unwrap().save(&path).unwrap();
}

#[test]
fn image_body_context_menu_crops_with_a_handle_in_select_edit_and_move() {
    for tool in [Tool::Select, Tool::Edit, Tool::Move, Tool::Hand] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 255].repeat(60 * 40), 60, 40).unwrap();
        app.editor
            .as_mut()
            .unwrap()
            .image_bytes(0, [100., 350., 400., 550.], "test.png", &png, None)
            .unwrap();
        app.refresh(0);
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let s = app.selection_for(0, Target::Added(0)).unwrap();
        let p = &app.editor.as_ref().unwrap().info.pages[0];
        let local = s.view_rect(p);
        let pos = sheet_origin(&app) + local.center().to_vec2() * app.zoom;
        let out = input_frame(&ctx, &mut app, vec![]);
        assert!(
            !out.platform_output
                .accesskit_update
                .as_ref()
                .unwrap()
                .nodes
                .iter()
                .any(|(_, n)| n.label() == Some("Rogner une image"))
        );
        for pressed in [true, false] {
            input_frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(pos),
                    pointer_button(pos, egui::PointerButton::Secondary, pressed),
                ],
            );
        }
        let menu = input_frame(&ctx, &mut app, vec![]);
        for label in ["Copier Ctrl+C", "Couper Ctrl+X", "Coller Ctrl+V", "Rogner"] {
            assert!(
                menu.platform_output
                    .accesskit_update
                    .as_ref()
                    .unwrap()
                    .nodes
                    .iter()
                    .any(|(_, n)| n.label() == Some(label)),
                "{label}, {tool:?}, labels {:?}, context {:?}",
                menu.platform_output
                    .accesskit_update
                    .as_ref()
                    .unwrap()
                    .nodes
                    .iter()
                    .filter_map(|(_, n)| n.label())
                    .collect::<Vec<_>>(),
                app.image_context.as_ref().map(|s| s.target)
            );
        }
        click_named_control(&ctx, &mut app, "Rogner");
        assert!(app.image_crop.is_some(), "{tool:?}: {:?}", app.message);
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let start = sheet_origin(&app) + local.max.to_vec2() * app.zoom;
        let end = start - Vec2::new(60., 40.) * app.zoom;
        drag_pointer(&ctx, &mut app, start, end);
        let before = app.editor.as_ref().unwrap().bytes.clone();
        click_named_control(&ctx, &mut app, "Appliquer le rognage");
        assert!(app.image_crop.is_none(), "{:?}", app.message);
        let e = app.editor.as_mut().unwrap();
        let (_, cropped) = e
            .image_for_ocr(0, pdfnorris::ocr::ImageSource::Original(0))
            .unwrap();
        assert!(
            (cropped[2] - cropped[0] - 240.).abs() < 0.1
                && (cropped[3] - cropped[1] - 160.).abs() < 0.1,
            "{tool:?} {cropped:?}"
        );
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("test-output/43-rogner-{tool:?}.pdf"));
        e.save(&path).unwrap();
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
    }
}

#[test]
fn form_context_menu_exposes_members_without_changing_the_tool_or_zoom_and_is_undoable() {
    use pdfcraft_cos::{Dict, Object, Stream};
    for tool in [Tool::Select, Tool::Edit] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let e = app.editor.as_mut().unwrap();
        e.change(false, |doc| {
            let mut source = pdfcraft_create::blank(180., 120., 1).unwrap();
            let page = pdfcraft_model::pages(&source)[0].obj;
            let stream = source.add(Stream::flate(
                Dict::new(),
                b"0 G 2 w 10 10 m 160 100 l S 0.3 0.8 0.4 rg 20 20 20 20 re f",
            ));
            source
                .update_dict(page, |d| {
                    d.set(b"Contents".to_vec(), Object::Ref(stream));
                })
                .unwrap();
            let (form, _) = pdfcraft_organize::page_as_form(doc, &source, 0).unwrap();
            let page = pdfcraft_model::pages(doc)[0].clone();
            let mut resources = page
                .dict
                .get(b"Resources")
                .and_then(|r| doc.dict(r))
                .unwrap_or_default();
            let mut xo = Dict::new();
            xo.set(b"Schema".to_vec(), Object::Ref(form));
            resources.set(b"XObject".to_vec(), Object::Dict(xo));
            let stream = doc.add(Stream::flate(
                Dict::new(),
                b"q 1 0 0 1 100 400 cm /Schema Do Q",
            ));
            let old = page.dict.get(b"Contents").unwrap().clone();
            doc.update_dict(page.obj, |d| {
                d.set(b"Resources".to_vec(), Object::Dict(resources));
                d.set(
                    b"Contents".to_vec(),
                    Object::Array(vec![old, Object::Ref(stream)]),
                );
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
        let before = e.bytes.clone();
        app.refresh(0);
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let s = app.selection_for(0, Target::Image(0)).unwrap();
        let rect = s.view_rect(&app.editor.as_ref().unwrap().info.pages[0]);
        let pos = sheet_origin(&app) + rect.center().to_vec2() * app.zoom;
        for pressed in [true, false] {
            input_frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(pos),
                    pointer_button(pos, egui::PointerButton::Secondary, pressed),
                ],
            );
        }
        click_named_control(&ctx, &mut app, "Dissocier le schéma");
        assert!(app.message.is_none(), "{:?}", app.message);
        assert!(app.tool == tool);
        assert_eq!(app.zoom, 0.8);
        assert!(app.selected.is_none() && app.image_context.is_none());
        let e = app.editor.as_mut().unwrap();
        assert!(pdfcraft_edit::page_images(&e.doc, 0).unwrap().is_empty());
        assert!(!e.drawings(0).unwrap().is_empty());
        e.undo().unwrap();
        assert_eq!(e.bytes, before);
    }
}

#[test]
fn image_context_cut_and_paste_uses_the_image_snapshot_in_another_pdf() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Select);
    app.fit = Fit::Manual;
    app.zoom = 0.8;
    let png = pdfnorris::ocr::encode_png(&[20, 180, 60, 255].repeat(60 * 40), 60, 40).unwrap();
    app.editor
        .as_mut()
        .unwrap()
        .image_bytes(0, [100., 350., 400., 550.], "test.png", &png, None)
        .unwrap();
    app.refresh(0);
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let pos = sheet_origin(&app) + Vec2::new(250., 392.) * app.zoom;
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Secondary, pressed),
            ],
        );
    }
    click_named_control(&ctx, &mut app, "Couper Ctrl+X");
    assert!(app.copied_image.is_some());
    assert!(
        pdfcraft_edit::page_images(&app.editor.as_ref().unwrap().doc, 0)
            .unwrap()
            .is_empty()
    );
    let d = pdfcraft_create::blank(595., 842., 1).unwrap();
    app.insert_document(
        Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap(),
    );
    app.set_workspace(&ctx, Workspace::Edit);
    // Match the Windows event bridge for an image clipboard: only key-up
    // is forwarded, because key-down attempts a text paste in egui-winit.
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
    );
    assert_eq!(
        pdfcraft_edit::page_images(&app.editor.as_ref().unwrap().doc, 0)
            .unwrap()
            .len(),
        1,
        "{:?}",
        app.message
    );
    app.undo_redo(false);
    assert!(
        pdfcraft_edit::page_images(&app.editor.as_ref().unwrap().doc, 0)
            .unwrap()
            .is_empty()
    );
    app.activate_document(0);
    app.undo_redo(false);
    assert_eq!(
        pdfcraft_edit::page_images(&app.editor.as_ref().unwrap().doc, 0)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn thumbnail_context_menu_duplicates_and_undoes_in_each_workspace() {
    for mode in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.set_workspace(&ctx, mode);
        app.thumbnails = true;
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let out = input_frame(&ctx, &mut app, vec![]);
        let label = if mode == Workspace::Pages {
            "Page 1 · double-cliquer pour lire"
        } else {
            "Lire la page 1"
        };
        let r = out
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap()
            .1
            .bounds()
            .unwrap();
        let pos = Pos2::new(((r.x0 + r.x1) / 2.) as f32, ((r.y0 + r.y1) / 2.) as f32);
        for pressed in [true, false] {
            input_frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(pos),
                    pointer_button(pos, egui::PointerButton::Secondary, pressed),
                ],
            );
        }
        let before = app.editor.as_ref().unwrap().bytes.clone();
        click_named_control(&ctx, &mut app, "Dupliquer");
        assert_eq!(
            app.editor.as_ref().unwrap().info.pages.len(),
            2,
            "{}: {:?}",
            label,
            app.message
        );
        assert!(app.workspace == mode);
        app.undo_redo(false);
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    }
}

#[test]
fn modified_tabs_keep_the_open_button_visible_without_moving_the_next_tab() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    for n in 0..6 {
        let d = pdfcraft_create::from_text("", "Document", (595., 842.), 12.).unwrap();
        let mut e =
            Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap();
        e.path = Some(PathBuf::from(format!("Document long {n}.pdf")));
        app.insert_document(e);
    }
    app.activate_document(0);
    let frame = |app: &mut App| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(920., 640.))),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        out
    };
    for _ in 0..3 {
        frame(&mut app);
    }
    let before = frame(&mut app);
    let bounds = |out: &egui::FullOutput, label: &str| {
        out.platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap()
            .1
            .bounds()
            .unwrap()
    };
    let plus = bounds(&before, "Ouvrir un autre PDF");
    assert!(plus.x1 < 920. && plus.x1 - plus.x0 > 20.);
    app.editor
        .as_mut()
        .unwrap()
        .rewrite(0, 0, Some("Document modifié"), &Default::default())
        .unwrap();
    let after = frame(&mut app);
    assert_eq!(bounds(&after, "Ouvrir un autre PDF"), plus);
    assert!(after.shapes.iter().any(|s|matches!(&s.shape,egui::epaint::Shape::Circle(c) if c.fill==Color32::from_rgb(245,65,80))));
}

#[test]
fn collapsing_properties_keeps_the_selected_drawing_tool_and_scale() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Draw);
    app.fit = Fit::Manual;
    app.zoom = 0.7;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let width = app.canvas.width();
    click_named_control(&ctx, &mut app, "Replier les réglages");
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert!(app.properties_collapsed);
    assert_eq!(app.tool, Tool::Draw);
    assert_eq!(app.zoom, 0.7);
    assert!(app.canvas.width() > width + 150.);
    click_named_control(&ctx, &mut app, "Déplier les réglages");
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert!(!app.properties_collapsed);
    assert_eq!(app.tool, Tool::Draw);
    assert!((app.canvas.width() - width).abs() < 1.);
}

#[test]
fn document_tabs_keep_independent_content_history_and_view() {
    let (_, mut app) = setup();
    app.editor
        .as_mut()
        .unwrap()
        .rewrite(0, 0, Some("Premier document corrigé."), &Default::default())
        .unwrap();
    app.zoom = 0.75;
    app.fit = Fit::Manual;
    let first = app.editor.as_ref().unwrap().bytes.clone();
    let doc =
        pdfcraft_create::from_text("Second", "Deuxième document.", (595., 842.), 14.).unwrap();
    app.insert_document(
        Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap(),
    );
    assert_eq!(app.documents.len(), 2);
    assert!(!app.document_dirty(1));
    assert!(app.document_dirty(0));
    app.zoom = 1.5;
    app.fit = Fit::Manual;
    assert!(app.activate_document(0));
    assert_eq!(app.editor.as_ref().unwrap().bytes, first);
    assert_eq!(app.zoom, 0.75);
    assert!(app.editor.as_ref().unwrap().can_undo());
    assert!(app.activate_document(1));
    assert_eq!(app.zoom, 1.5);
    assert!(!app.editor.as_ref().unwrap().can_undo());
    app.close_document(1);
    assert_eq!(app.documents.len(), 1);
    assert_eq!(app.editor.as_ref().unwrap().bytes, first);
}

#[test]
fn bold_text_can_be_enlarged_with_a_corner_without_crashing_or_losing_its_style() {
    for (added, corner) in [(false, 0), (false, 2), (true, 1), (true, 3)] {
        let (ctx, mut app) = setup();
        app.set_workspace(&ctx, Workspace::Edit);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        app.fonts = typography::FontBook::discover();
        let target = if added {
            let e = app.editor.as_mut().unwrap();
            let index = e.added(0).len();
            e.add_text(
                0,
                AddedText {
                    rect: [60., 550., 320., 585.],
                    text: "Bloc ajouté à agrandir".into(),
                    size: 14.,
                    ..Default::default()
                },
            )
            .unwrap();
            // Formatting converts the added object into native rich text. Its old
            // index now identifies this neighbour and must never be resized instead.
            e.add_text(
                0,
                AddedText {
                    rect: [60., 450., 320., 485.],
                    text: "Voisin intact".into(),
                    size: 14.,
                    ..Default::default()
                },
            )
            .unwrap();
            Target::Added(index)
        } else {
            Target::Block(0)
        };
        let original = app.editor.as_ref().unwrap().bytes.clone();
        let neighbour = app.editor.as_ref().unwrap().added(0).iter().find_map(|c| {
            if let Content::Text(t) = c {
                (t.text == "Voisin intact").then_some(t.clone())
            } else {
                None
            }
        });
        let source = app.selection_for(0, target).unwrap();
        let draft = source.draft.clone();
        let source_width = source
            .view_rect(&app.editor.as_ref().unwrap().info.pages[0])
            .width();
        app.begin_text(&ctx, source);
        app.inline.as_mut().unwrap().selection.scope_all = true;
        app.font_variant(&ctx, true, false);
        assert!(
            !app.inline
                .as_ref()
                .unwrap()
                .selection
                .font_bindings
                .is_empty(),
            "The regression must exercise a newly embedded bold font"
        );
        for _ in 0..200 {
            input_frame(&ctx, &mut app, vec![]);
            if app
                .inline
                .as_ref()
                .is_some_and(|i| i.screen.is_positive() && !i.focus)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let r = app.inline.as_ref().unwrap().screen;
        assert!(r.is_positive());
        let start = [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ][corner];
        let delta = Vec2::new(
            if corner == 0 || corner == 3 {
                -48.
            } else {
                48.
            },
            if corner < 2 { -24. } else { 24. },
        );
        drag_pointer(&ctx, &mut app, start, start + delta);
        assert!(app.message.is_none(), "{:?}", app.message);
        let e = app.editor.as_mut().unwrap();
        let blocks = e.blocks(0).unwrap();
        let index = blocks
            .iter()
            .position(|b| b.editor_text == draft)
            .expect("The selected block must survive");
        let b = &blocks[index];
        assert!(
            b.rect[2] - b.rect[0] > source_width as f64 + 40.,
            "Block not enlarged: {:?}",
            b.rect
        );
        assert!(
            (b.size - 14.).abs() < 0.01,
            "Resizing must not stretch the font"
        );
        let rich = e.text_formatting(0, index).unwrap();
        assert!(rich.spans.iter().any(|s| s.format.bold == Some(true)));
        if let Some(neighbour) = neighbour {
            assert!(e.added(0).iter().any(|c| matches!(c, Content::Text(t) if t.text == neighbour.text && t.rect == neighbour.rect)));
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "test-output/34-gras-{}-{corner}.pdf",
            if added { "ajout" } else { "origine" }
        ));
        e.save(&path).unwrap();
        let reopened = Editor::open(&path).unwrap();
        assert_eq!(
            reopened
                .text(0)
                .unwrap()
                .plain_text()
                .matches(&draft)
                .count(),
            1
        );
        e.undo().unwrap();
        e.undo().unwrap();
        assert_eq!(
            e.bytes, original,
            "One undo per formatting/resize operation"
        );
    }
}

#[test]
fn turned_text_is_edited_on_its_axis_and_keeps_its_orientation_on_reopen() {
    let (ctx, mut app) = setup();
    use pdfcraft_cos::{Dict, Object, Stream};
    let mut doc = pdfcraft_create::blank(595., 842., 1).unwrap();
    let page = pdfcraft_model::pages(&doc)[0].obj;
    let mut font = Dict::new();
    for (key, name) in [
        ("Type", "Font"),
        ("Subtype", "Type1"),
        ("BaseFont", "Helvetica"),
    ] {
        font.set(
            key.as_bytes().to_vec(),
            Object::Name(name.as_bytes().to_vec()),
        );
    }
    let mut fonts = Dict::new();
    fonts.set(b"F1".to_vec(), Object::Dict(font));
    let mut resources = Dict::new();
    resources.set(b"Font".to_vec(), Object::Dict(fonts));
    let stream = doc.add(Stream::flate(
        Dict::new(),
        b"0 G 100 600 80 180 re S BT /F1 14 Tf 0 1 -1 0 140 640 Tm (Cibles) Tj ET",
    ));
    doc.update_dict(page, |page| {
        page.set(b"Resources".to_vec(), Object::Dict(resources));
        page.set(b"Contents".to_vec(), Object::Ref(stream));
    })
    .unwrap();
    app.editor = Some(
        Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap(),
    );
    let selection = app.selection_for(0, Target::Block(0)).unwrap();
    let mut inline =
        inline::Inline::new(&ctx, app.editor.as_ref().unwrap(), selection, 1.).unwrap();
    inline.background.texture = Some(ctx.load_texture(
        "turned-text-test",
        egui::ColorImage::filled([1, 1], Color32::WHITE),
        Default::default(),
    ));
    inline.cursor = Some(egui::text::CCursorRange::two(
        egui::text::CCursor::new(0),
        egui::text::CCursor::new("Cibles".len()),
    ));
    for frame in 0..4 {
        let input = egui::RawInput {
            events: if frame == 3 {
                vec![egui::Event::Text("Domicile".into())]
            } else {
                vec![]
            },
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let rect = Rect::from_min_size(ui.clip_rect().min, egui::vec2(600., 600.));
            inline.draw(ui, rect, 1.);
        });
        if frame == 3 {
            assert!(out.shapes.iter().any(|shape| matches!(
                &shape.shape,
                egui::Shape::Text(text) if (text.angle + std::f32::consts::FRAC_PI_2).abs() < 0.01
            )));
        }
        out.textures_delta.clear();
    }
    assert!(inline.screen.height() > inline.screen.width());
    assert_eq!(inline.selection.draft, "Domicile");
    assert_eq!(
        inline.displayed_lines("Domicile").as_deref(),
        Some("Domicile")
    );
    app.inline = Some(inline);
    assert!(app.finish_text(), "{:?}", app.message);
    let reopened = Editor::from_bytes((*app.editor.as_ref().unwrap().bytes).clone()).unwrap();
    let blocks = reopened.blocks(0).unwrap();
    assert!((blocks[0].rotation - 90.).abs() < 0.1);
    assert_eq!(blocks[0].editor_text, "Domicile");
}

#[test]
fn shrinking_text_container_reflows_without_changing_font_size() {
    let (ctx, app) = setup();
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    let mut preview = inline::Inline::new(&ctx, app.editor.as_ref().unwrap(), s, 1.).unwrap();
    preview.reflow = true;
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let a = preview
            .layout(
                ui,
                "Un paragraphe assez long pour changer de ligne.",
                1.,
                400.,
            )
            .unwrap();
        let b = preview
            .layout(
                ui,
                "Un paragraphe assez long pour changer de ligne.",
                1.,
                100.,
            )
            .unwrap();
        assert!(b.rows.len() > a.rows.len());
        assert_eq!(
            a.job.sections[0].format.font_id.size,
            b.job.sections[0].format.font_id.size
        );
        assert!((b.job.sections[0].format.font_id.size - 14.).abs() < 0.01);
    });
    out.textures_delta.clear();
}

#[test]
fn pinch_and_ctrl_wheel_zoom_document_without_zooming_interface() {
    let (ctx, mut app) = setup();
    let pointer = app.canvas.center();
    let old = app.zoom;
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(pointer), egui::Event::Zoom(1.25)],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert!((app.zoom - old * 1.25).abs() < 0.01);
    assert!(app.fit == Fit::Manual);
    assert_eq!(ctx.zoom_factor(), 1.);
    let old = app.zoom;
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![
                egui::Event::ModifiersChanged(Modifiers::CTRL),
                egui::Event::PointerMoved(pointer),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., 80.),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::CTRL,
                },
            ],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert!(app.zoom > old);
    assert_eq!(ctx.zoom_factor(), 1.);
}

#[test]
fn overview_shows_page_thumbnails_and_opens_selected_page() {
    let (ctx, mut app) = setup();
    let d = pdfcraft_create::blank(595., 842., 6).unwrap();
    app.editor = Some(
        Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap(),
    );
    app.workspace = Workspace::Pages;
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    assert!(!app.thumbnail_visible.is_empty());
    app.page = 4;
    app.open_page(4);
    assert!(app.workspace == Workspace::Read);
    assert_eq!(app.jump, Some(4));
    assert!(app.thumbnails);
}

#[test]
fn dragging_a_thumbnail_reorders_the_actual_pdf() {
    let (ctx, mut app) = setup();
    let mut d = pdfcraft_create::blank(595., 842., 3).unwrap();
    for page in 0..3 {
        pdfcraft_edit::add_content(
            &mut d,
            page,
            &Content::Text(AddedText {
                rect: [40., 700., 500., 740.],
                text: format!("Contenu numéro {}", page + 1),
                ..Default::default()
            }),
        )
        .unwrap();
    }
    app.editor = Some(
        Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap(),
    );
    app.workspace = Workspace::Pages;
    // A known thumbnail makes the dragged preview observable in the actual paint output.
    app.raster = Default::default();
    let texture = ctx.load_texture(
        "dragged-page-test",
        egui::ColorImage::new([2, 2], vec![Color32::WHITE; 4]),
        Default::default(),
    );
    let texture_id = texture.id();
    app.raster.thumbs.insert(0, texture);
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let columns = ((app.canvas.width() + 20.) / 206.).floor().max(1.) as usize;
    let card_width = ((app.canvas.width() - 20. * (columns - 1) as f32) / columns as f32).min(250.);
    let first = app.canvas.min + Vec2::new(card_width / 2., 90.);
    // Drop in the right half: the insertion marker means *after* the second page.
    let second = first + Vec2::new(card_width * 1.25 + 20., 0.);
    for (stage, events) in [
        vec![
            egui::Event::PointerMoved(first),
            egui::Event::PointerButton {
                pos: first,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        vec![egui::Event::PointerMoved(second)],
        vec![egui::Event::PointerButton {
            pos: second,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    ]
    .into_iter()
    .enumerate()
    {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        if stage == 1 {
            assert_eq!(app.page_drag, Some(0));
            let thumbnails: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| {
                    if let egui::epaint::Shape::Mesh(mesh) = &s.shape {
                        (mesh.texture_id == texture_id).then(|| mesh.calc_bounds())
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(
                thumbnails.len(),
                2,
                "Source thumbnail and moving preview must both be painted"
            );
            assert!(
                thumbnails
                    .iter()
                    .any(|r| r.left() > second.x && r.width() < 146.)
            );
            assert!(out.shapes.iter().any(|s| matches!(&s.shape,
                egui::epaint::Shape::LineSegment { points, stroke }
                    if stroke.width == 4. && stroke.color == icons::ACCENT && points[0].x > second.x
            )), "A visible insertion marker must precede the drop");
            assert!(
                !app.editor.as_ref().unwrap().can_undo(),
                "Moving the pointer must not edit the PDF"
            );
        }
    }
    let e = app.editor.as_ref().unwrap();
    assert!(e.text(0).unwrap().plain_text().contains("numéro 2"));
    assert!(e.text(1).unwrap().plain_text().contains("numéro 1"));
    assert!(e.can_undo());
    let reopened = Editor::from_bytes((*e.bytes).clone()).unwrap();
    assert!(reopened.text(0).unwrap().plain_text().contains("numéro 2"));
    assert!(reopened.text(1).unwrap().plain_text().contains("numéro 1"));
    assert_eq!(app.page_drag, None);
}

#[test]
fn page_drag_scrolls_to_hidden_rows_and_escape_cancels_the_drop() {
    let (ctx, mut app) = setup();
    let d = pdfcraft_create::blank(595., 842., 24).unwrap();
    app.editor = Some(
        Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap(),
    );
    app.raster = Default::default();
    app.workspace = Workspace::Pages;
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
    out.textures_delta.clear();
    let first = app.canvas.min + Vec2::new(100., 90.);
    let bottom = Pos2::new(first.x, app.canvas.bottom() - 4.);
    let initially_visible = app.thumbnail_visible.clone();
    for events in [
        vec![
            egui::Event::PointerMoved(first),
            egui::Event::PointerButton {
                pos: first,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        vec![egui::Event::PointerMoved(bottom)],
    ] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
    }
    for _ in 0..90 {
        let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
        out.textures_delta.clear();
    }
    assert_eq!(app.page_drag, Some(0));
    assert!(
        app.thumbnail_visible
            .iter()
            .any(|p| !initially_visible.contains(p)),
        "Holding near the edge must reveal hidden pages"
    );
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(app.page_drag, None);
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: bottom,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    assert!(!app.editor.as_ref().unwrap().can_undo());
}

#[test]
fn plain_wheel_scrolls_without_changing_zoom() {
    let (ctx, mut app) = setup();
    let old = app.zoom;
    let pointer = app.canvas.center();
    let mut out = ctx.run_ui(
        egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -100.),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                },
            ],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(app.zoom, old);
    assert!(app.scroll_offset.y > 0.);
}
#[test]
fn enter_inserts_a_line_break_in_existing_text() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Edit);
    let mut selection = app.selection_for(0, Target::Block(0)).unwrap();
    selection.draft = "Premieresuite".into();
    app.begin_text(&ctx, selection);
    app.inline.as_mut().unwrap().cursor =
        Some(egui::text::CCursorRange::one(egui::text::CCursor::new(8)));
    let id = egui::Id::new("direct-text");
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if ctx.memory(|m| m.has_focus(id)) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(ctx.memory(|m| m.has_focus(id)));
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let inline = app.inline.as_ref().unwrap();
    assert_eq!(inline.selection.draft, "Premiere\nsuite");
    assert_eq!(inline.cursor.unwrap().primary.index.0, 9);
    assert!(app.finish_text(), "{:?}", app.message);
    let text = app.editor.as_ref().unwrap().text(0).unwrap().plain_text();
    assert!(text.contains("Premiere\nsuite"), "{text:?}");
}

#[test]
fn ctrl_enter_commits_source_text_and_keeps_previous_raster_visible() {
    let (ctx, mut app) = setup();
    let selection = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, selection);
    app.inline.as_mut().unwrap().selection.draft = "Texte corrigé directement.".into();
    let texture = ctx.load_texture(
        "previous-page",
        egui::ColorImage::new([1, 1], vec![Color32::WHITE]),
        Default::default(),
    );
    let id = texture.id();
    app.raster.frames.insert(
        0,
        raster::Frame {
            texture,
            scale: 1.,
            generation: 1,
        },
    );
    let input = egui::RawInput {
        events: vec![egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |_ui| app.shortcuts(&ctx));
    output.textures_delta.clear();
    assert_eq!(
        app.raster.frames.get(&0).unwrap().texture.id(),
        id,
        "The old page must remain visible until replacement"
    );
    let e = app.editor.as_ref().unwrap();
    let text = e.text(0).unwrap().plain_text();
    assert!(text.contains("corrigé directement"), "{text}");
    assert!(!text.contains("original"));
    assert!(app.inline.as_ref().is_some_and(|i| !i.committed));
}
#[test]
fn fit_width_adapts_to_properties_without_clipping_and_restores_the_reading_position() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Edit);
    let b = app.editor.as_ref().unwrap().blocks(0).unwrap().remove(0);
    app.editor
        .as_mut()
        .unwrap()
        .move_block(0, 0, [0., 390. - b.rect[1]])
        .unwrap();
    app.refresh(0);
    app.scroll_offset.y = 280.;
    for _ in 0..4 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let before = (app.zoom, app.scroll_offset, sheet_origin(&app));
    let p = &app.editor.as_ref().unwrap().info.pages[0];
    let local = app.selection_for(0, Target::Block(0)).unwrap().view_rect(p);
    let pos = before.2 + local.center().to_vec2() * app.zoom;
    assert!(app.canvas.contains(pos), "Test target must be visible");
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                pointer_button(pos, egui::PointerButton::Primary, pressed),
            ],
        );
    }
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app
            .inline
            .as_ref()
            .is_some_and(|i| i.screen.is_positive() && !i.focus)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(app.right_rect.is_positive());
    assert!(app.inline.is_some());
    assert!(
        app.zoom < before.0,
        "Fit must shrink to the remaining page area"
    );
    let fitted_zoom = app.zoom;
    let left = sheet_origin(&app).x;
    let right = left + app.editor.as_ref().unwrap().info.pages[0].width * app.zoom;
    assert!(
        left >= app.canvas.left() && right <= app.canvas.right(),
        "Both edges must remain visible"
    );
    assert_eq!(app.scroll_offset.x, 0.);
    let before_center = (before.1.y + app.canvas.height() / 2.) / before.0;
    let after_center = (app.scroll_offset.y + app.canvas.height() / 2.) / app.zoom;
    assert!(
        (before_center - after_center).abs() < 1.,
        "Keep the same PDF point at the viewport center"
    );
    app.inline.as_mut().unwrap().selection.draft = "Exercice 2".into();
    assert!(app.commit_text_keep_focus(&ctx));
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert_eq!(app.zoom, fitted_zoom);
    let blank = Pos2::new(app.canvas.right() - 30., app.canvas.bottom() - 80.);
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(blank),
                pointer_button(blank, egui::PointerButton::Primary, pressed),
            ],
        );
    }
    for _ in 0..4 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert!(app.selected.is_none(), "Blank click must leave editing");
    assert!(!app.right_rect.is_positive());
    assert_eq!(
        app.zoom, before.0,
        "Closing properties changed the fit zoom"
    );
    assert!((app.scroll_offset - before.1).length() < 0.1);
    assert!(
        (sheet_origin(&app) - before.2).length() < 0.1,
        "Page moved on closing"
    );
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("Exercice 2")
    );
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1180., 720.))),
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert!(
        app.zoom > before.0,
        "Fit must still follow an actual window resize"
    );
}

#[test]
fn text_tool_drag_selects_characters_inside_the_editor_instead_of_starting_a_marquee() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Edit);
    app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app
            .inline
            .as_ref()
            .is_some_and(|i| i.screen.is_positive() && !i.focus)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let r = app.inline.as_ref().unwrap().screen;
    drag_pointer(
        &ctx,
        &mut app,
        r.left_center() + Vec2::new(16., 0.),
        r.left_center() + Vec2::new(90., 0.),
    );
    let range = egui::TextEdit::load_state(&ctx, egui::Id::new("direct-text"))
        .unwrap()
        .cursor
        .char_range()
        .unwrap();
    assert_ne!(
        range.primary.index, range.secondary.index,
        "Dragging must select characters"
    );
    assert!(app.marquee.selected.is_empty());
    assert!(app.inline.as_ref().is_some_and(|i| !i.committed));
    assert!(!app.editor.as_ref().unwrap().dirty());
}

#[test]
fn typing_formatting_and_ctrl_enter_keep_the_caret_zoom_and_document_position() {
    use egui::text::{CCursor, CCursorRange};
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.tool = Tool::Edit;
    app.fit = Fit::Manual;
    app.zoom = 1.4;
    app.thumbnails = false;
    app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app
            .inline
            .as_ref()
            .is_some_and(|i| i.screen.is_finite() && !i.focus)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let id = egui::Id::new("direct-text");
    let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(5))));
    state.store(&ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
    input_frame(&ctx, &mut app, vec![egui::Event::Text(" nouveau".into())]);
    assert!(ctx.memory(|m| m.has_focus(id)));
    assert!(
        app.inline
            .as_ref()
            .unwrap()
            .selection
            .draft
            .starts_with("Texte nouveau")
    );
    let caret = egui::TextEdit::load_state(&ctx, id)
        .unwrap()
        .cursor
        .char_range()
        .unwrap();
    let position = app.scroll_offset;
    app.apply_format(
        &ctx,
        pdfnorris::rich::Format {
            color: Some([0.1, 0.2, 0.7]),
            ..Default::default()
        },
        None,
    );
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    assert!(ctx.memory(|m| m.has_focus(id)));
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
    );
    for _ in 0..50 {
        input_frame(&ctx, &mut app, vec![]);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(app.message.is_none(), "{:?}", app.message);
    assert!(
        ctx.memory(|m| m.has_focus(id)),
        "Focus after commit: {:?}",
        ctx.memory(|m| m.focused())
    );
    assert_eq!(
        egui::TextEdit::load_state(&ctx, id)
            .unwrap()
            .cursor
            .char_range()
            .unwrap(),
        caret
    );
    assert_eq!(app.zoom, 1.4);
    assert!((app.scroll_offset - position).length() < 0.01);
    input_frame(&ctx, &mut app, vec![egui::Event::Text(" ici".into())]);
    assert!(
        app.inline
            .as_ref()
            .unwrap()
            .selection
            .draft
            .starts_with("Texte nouveau ici")
    );
    let saved = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test-output/32-focus-enregistrement.pdf");
    app.editor.as_mut().unwrap().save(&saved).unwrap();
    assert!(app.save_keep_focus(&ctx, false), "{:?}", app.message);
    for _ in 0..1000 {
        input_frame(&ctx, &mut app, vec![]);
        if app.work.saving.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(app.work.saving.is_none());
    assert!(ctx.memory(|m| m.has_focus(id)));
    assert_eq!(app.zoom, 1.4);
    assert!((app.scroll_offset - position).length() < 0.01);
    assert!(
        Editor::open(&saved)
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("nouveau ici")
    );
    assert!(app.finish_text());
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("nouveau ici")
    );
}
#[test]
fn outside_click_commits_and_escape_discards() {
    let (ctx, mut app) = setup();
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    let inline = app.inline.as_mut().unwrap();
    inline.selection.draft = "Correction par clic extérieur".into();
    inline.screen = Rect::from_min_size(Pos2::new(200., 100.), Vec2::new(200., 50.));
    app.canvas = Rect::from_min_max(Pos2::new(100., 40.), Pos2::new(950., 700.));
    let input = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(Pos2::new(600., 400.)),
            egui::Event::PointerButton {
                pos: Pos2::new(600., 400.),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.frame_ui(ui));
    output.textures_delta.clear();
    assert!(
        app.editor
            .as_ref()
            .unwrap()
            .text(0)
            .unwrap()
            .plain_text()
            .contains("clic extérieur")
    );
    app.inline = None;
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    app.inline.as_mut().unwrap().selection.draft = "Ne pas garder".into();
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let input = egui::RawInput {
        events: vec![egui::Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |_| app.shortcuts(&ctx));
    output.textures_delta.clear();
    assert!(app.inline.is_none());
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
}
#[test]
fn source_free_preview_preserves_page_colour_and_does_not_edit_document() {
    let (_, app) = setup();
    let e = app.editor.as_ref().unwrap();
    let before = e.bytes.clone();
    let preview = e.preview_without(0, Some(0), None).unwrap();
    let parsed = Editor::from_bytes(preview.as_ref().clone()).unwrap();
    assert!(parsed.text(0).unwrap().plain_text().trim().is_empty());
    assert_eq!(e.bytes, before);
    assert!(!e.dirty());
}

#[test]
fn properties_recenter_the_page_in_the_visible_canvas_and_keep_manual_zoom() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.tool = Tool::Edit;
    app.fit = Fit::Manual;
    app.zoom = 0.8;
    input_frame(&ctx, &mut app, vec![]);
    let zoom = app.zoom;
    app.selected = app.selection_for(0, Target::Block(0));
    input_frame(&ctx, &mut app, vec![]);
    input_frame(&ctx, &mut app, vec![]);
    for collapsed in [false, true, false] {
        app.properties_collapsed = collapsed;
        input_frame(&ctx, &mut app, vec![]);
        input_frame(&ctx, &mut app, vec![]);
        assert_eq!(app.zoom, zoom);
        let page = app.editor.as_ref().unwrap().info.pages[0].width;
        let center = sheet_origin(&app).x + page * app.zoom / 2.;
        assert!(
            (center - app.canvas.center().x).abs() <= 10.,
            "page {center}, canvas {:?}",
            app.canvas
        );
    }
}

#[test]
fn large_pdf_draws_image_pixels_at_current_pointer_before_release() {
    for tool in [Tool::Select, Tool::Move] {
        let (ctx, mut app) = setup();
        let doc = pdfcraft_create::blank(595., 842., 120).unwrap();
        let bytes = pdfcraft_cos::write_full(&doc, &Default::default()).unwrap();
        let mut editor = Editor::from_bytes(bytes).unwrap();
        let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 255].repeat(20 * 20), 20, 20).unwrap();
        editor
            .image_bytes(0, [130., 525., 230., 625.], "test.png", &png, None)
            .unwrap();
        let revision = editor.revision();
        assert!(use_outline_gesture(&editor));
        app.editor = Some(editor);
        app.refresh(0);
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let selection = app.selection_for(0, Target::Added(0)).unwrap();
        let page = &app.editor.as_ref().unwrap().info.pages[0];
        let local = selection.view_rect(page).center().to_vec2();
        app.selected = Some(selection);
        if tool == Tool::Select {
            app.marquee.selected = app.editor.as_ref().unwrap().selection_items(0).unwrap();
        }
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let start = sheet_origin(&app) + local * app.zoom;
        let end = start + Vec2::new(32., 16.);
        input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(start)]);
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(start, egui::PointerButton::Primary, true)],
        );
        let texture = ctx.load_texture(
            "page-drag-test",
            egui::ColorImage::filled([32, 32], Color32::RED),
            Default::default(),
        );
        app.raster.frames.insert(
            0,
            raster::Frame {
                texture,
                scale: 0.8,
                generation: 1,
            },
        );
        let out = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(end)]);
        let id = app.raster.frames[&0].texture.id();
        assert!(
            out.shapes
                .iter()
                .any(|shape| matches!(&shape.shape, egui::Shape::Mesh(mesh)
            if mesh.texture_id==id && mesh.calc_bounds().center().distance(end)<1.
            && (mesh.calc_bounds().width()-80.).abs()<1.
            && mesh.vertices.iter().all(|v|v.uv.x>0. && v.uv.x<1.))),
            "Missing moving page pixels for {tool:?}"
        );
        if tool == Tool::Select {
            assert!(app.marquee.is_moving());
            assert!(app.marquee.page_texture(0).is_none());
        } else {
            assert!(app.drag.as_ref().unwrap().text_preview.is_none());
        }
        assert_eq!(app.editor.as_ref().unwrap().revision(), revision);
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(end, egui::PointerButton::Primary, false)],
        );
        let editor = app.editor.as_ref().unwrap();
        assert_ne!(editor.revision(), revision);
        let moved = editor.added(0)[0].rect();
        assert!(
            moved
                .iter()
                .zip([170., 505., 270., 605.])
                .all(|(a, b)| (*a - b).abs() < 0.001)
        );
        if tool == Tool::Select {
            let page = &editor.info.pages[0];
            let [x, y] = page.user_to_view(moved[2] as f32, moved[1] as f32);
            let corner = sheet_origin(&app) + Vec2::new(x, y) * app.zoom + Vec2::splat(3.);
            drag_pointer(&ctx, &mut app, corner, corner + Vec2::splat(32.));
            let resized = app.editor.as_ref().unwrap().added(0)[0].rect();
            assert!(
                (resized[2] - resized[0] - 140.).abs() < 0.001,
                "{resized:?}"
            );
            assert!(app.marquee.page_texture(0).is_none());
        }
    }
}

#[test]
fn moving_a_rotated_image_keeps_the_composed_background_on_the_page() {
    for tool in [Tool::Select, Tool::Move] {
        let (ctx, mut app) = setup();
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let editor = app.editor.as_mut().unwrap();
        let original_text = editor.blocks(0).unwrap()[0].rect;
        let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 180].repeat(20 * 20), 20, 20).unwrap();
        editor
            .image_bytes(0, [130., 475., 230., 525.], "test.png", &png, None)
            .unwrap();
        app.refresh(0);
        let selection = app.selection_for(0, Target::Added(0)).unwrap();
        app.rotate_objects(0, Some(selection), 37_f32.to_radians());
        if tool == Tool::Select {
            app.marquee.selected = app.editor.as_ref().unwrap().selection_items(0).unwrap().into_iter()
                .filter(|item| matches!(item.target, pdfnorris::selection::Target::Object(o) if o.kind == ObjectKind::Added))
                .collect();
        }
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let editor = app.editor.as_ref().unwrap();
        let before = editor.revision();
        let selection = app.selected.as_ref().unwrap();
        let center = selection.view_rect(&editor.info.pages[0]).center();
        let start = sheet_origin(&app) + center.to_vec2() * app.zoom;
        let end = start + Vec2::new(32., 16.);
        input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(start)]);
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(start, egui::PointerButton::Primary, true)],
        );
        input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(end)]);
        if tool == Tool::Select {
            assert!(app.marquee.is_moving());
            assert!(app.marquee.page_texture(0).is_none());
        } else {
            let drag = app.drag.as_ref().unwrap();
            assert!(drag.text_preview.is_none());
        }
        assert_eq!(app.editor.as_ref().unwrap().revision(), before);
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(end, egui::PointerButton::Primary, false)],
        );
        let editor = app.editor.as_ref().unwrap();
        assert_ne!(editor.revision(), before);
        assert_eq!(editor.blocks(0).unwrap()[0].rect, original_text);
    }
}

#[test]
fn rotation_dial_applies_once_and_original_restores_image_orientation() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_tool(&ctx, Tool::Move);
    let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 255].repeat(20 * 20), 20, 20).unwrap();
    app.editor
        .as_mut()
        .unwrap()
        .image_bytes(0, [130., 475., 230., 525.], "test.png", &png, None)
        .unwrap();
    app.refresh(0);
    app.selected = app.selection_for(0, Target::Added(0));
    let before = app.editor.as_ref().unwrap().revision();
    let mut output = input_frame(&ctx, &mut app, vec![]);
    let update = output.platform_output.accesskit_update.take().unwrap();
    let node = update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Angle de rotation"))
        .unwrap();
    let bounds = node.1.bounds().unwrap();
    let center = Pos2::new(
        ((bounds.x0 + bounds.x1) / 2.) as f32,
        ((bounds.y0 + bounds.y1) / 2.) as f32,
    );
    let start = center - Vec2::new(0., 24.);
    let end = center + Vec2::new(24., 0.);
    input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(start)]);
    input_frame(
        &ctx,
        &mut app,
        vec![pointer_button(start, egui::PointerButton::Primary, true)],
    );
    input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(end)]);
    assert_eq!(app.editor.as_ref().unwrap().revision(), before);
    input_frame(
        &ctx,
        &mut app,
        vec![pointer_button(end, egui::PointerButton::Primary, false)],
    );
    let selection = app.selected.clone().unwrap();
    let targets = app.object_rotation_targets(Some(&selection));
    let (angle, _) = app.rotation_state(0, &targets).unwrap();
    assert!(
        (angle.to_degrees() - 90.).abs() < 0.01,
        "angle {angle}, bounds {bounds:?}, right {:?}",
        app.right_rect
    );
    assert!((angle.to_degrees() - angle.to_degrees().round()).abs() < 0.001);
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::SetValue,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: node.0,
                data: Some(egui::accesskit::ActionData::NumericValue(37.)),
            },
        )],
    );
    let (angle, _) = app.rotation_state(0, &targets).unwrap();
    assert!((angle.to_degrees() - 37.).abs() < 0.001);
    let quad = app.rotated_frame(0, &targets).unwrap();
    let edge = quad[1] - quad[0];
    assert!((edge.angle().to_degrees() - 37.).abs() < 0.01);
    let output = input_frame(&ctx, &mut app, vec![]);
    let origin = sheet_origin(&app);
    let expected = quad.map(|point| origin + point.to_vec2() * app.zoom);
    assert!(
        output.shapes.iter().any(|shape| {
            if let egui::Shape::Path(path) = &shape.shape {
                path.closed
                    && path.points.len() == 4
                    && path
                        .points
                        .iter()
                        .zip(expected)
                        .all(|(a, b)| a.distance(b) < 0.1)
            } else {
                false
            }
        }),
        "The painted selection frame must follow the image angle"
    );
    click_named_control(&ctx, &mut app, "Augmenter la rotation de 1°");
    assert!((app.rotation_state(0, &targets).unwrap().0.to_degrees() - 38.).abs() < 0.001);
    click_named_control(&ctx, &mut app, "Diminuer la rotation de 1°");
    assert!((app.rotation_state(0, &targets).unwrap().0.to_degrees() - 37.).abs() < 0.001);
    let rotated = app.editor.as_ref().unwrap().bytes.clone();
    let mut reopened = App::from_context(&ctx, None);
    reopened.editor = Some(Editor::from_bytes((*rotated).clone()).unwrap());
    let saved_selection = reopened.selection_for(0, Target::Added(0)).unwrap();
    let reopened_frame = reopened.image_frame(&ctx, &saved_selection).unwrap();
    assert!(
        reopened_frame
            .iter()
            .zip(quad)
            .all(|(a, b)| a.distance(b) < 0.1)
    );
    click_named_control(&ctx, &mut app, "Original");
    let editor = app.editor.as_mut().unwrap();
    let rect = editor.added(0)[0].rect();
    assert!(
        rect.iter()
            .zip([130., 475., 230., 525.])
            .all(|(a, b)| (*a - b).abs() < 0.01),
        "{rect:?}"
    );
    editor.undo().unwrap();
    assert_eq!(editor.bytes, rotated);
}

#[test]
fn bottom_right_rotation_handle_rotates_an_image_without_resizing_it() {
    for tool in [Tool::Select, Tool::Move] {
        let (ctx, mut app) = setup();
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 255].repeat(20 * 20), 20, 20).unwrap();
        app.editor
            .as_mut()
            .unwrap()
            .image_bytes(0, [130., 475., 230., 525.], "test.png", &png, None)
            .unwrap();
        app.refresh(0);
        let editor = app.editor.as_ref().unwrap();
        let selection = app.selection_for(0, Target::Added(0)).unwrap();
        let view = selection.view_rect(&editor.info.pages[0]);
        if tool == Tool::Select {
            app.marquee.selected = editor.selection_items(0).unwrap().into_iter()
                .filter(|item| matches!(item.target, pdfnorris::selection::Target::Object(o) if o.kind == ObjectKind::Added)).collect();
        }
        app.selected = Some(selection);
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let origin = sheet_origin(&app);
        let center = origin + view.center().to_vec2() * app.zoom;
        let inset = if tool == Tool::Select { 19. } else { 16. };
        let grip = origin + view.right_bottom().to_vec2() * app.zoom + Vec2::splat(inset);
        let direction = grip - center;
        drag_pointer(
            &ctx,
            &mut app,
            grip,
            center + Vec2::new(-direction.y, direction.x),
        );
        let editor = app.editor.as_ref().unwrap();
        let image = editor.added(0)[0].rect();
        assert!(
            (image[2] - image[0] - 50.).abs() < 0.1,
            "{tool:?} {image:?}"
        );
        assert!(
            (image[3] - image[1] - 100.).abs() < 0.1,
            "{tool:?} {image:?}"
        );
    }
}

#[test]
fn selection_corners_resize_an_image_or_group_and_undo_together() {
    for count in [1, 2] {
        let (ctx, mut app) = setup();
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, Tool::Select);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 255].repeat(20 * 20), 20, 20).unwrap();
        for index in 0..count {
            let x = 130. + index as f64 * 70.;
            app.editor
                .as_mut()
                .unwrap()
                .image_bytes(0, [x, 375., x + 50., 425.], "test.png", &png, None)
                .unwrap();
        }
        app.refresh(0);
        let editor = app.editor.as_ref().unwrap();
        let original = editor.bytes.clone();
        let p = editor.info.pages[0].clone();
        app.marquee.selected = editor.selection_items(0).unwrap().into_iter()
            .filter(|item| matches!(item.target, pdfnorris::selection::Target::Object(o) if o.kind == ObjectKind::Added))
            .collect();
        assert_eq!(app.marquee.selected.len(), count);
        for _ in 0..2 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let [x, y] = p.user_to_view(130. + (count - 1) as f32 * 70. + 50., 375.);
        let corner = sheet_origin(&app) + Vec2::new(x, y) * app.zoom + Vec2::splat(3.);
        let output = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(corner)]);
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::ResizeNwSe
        );
        let delta = if count == 1 {
            Vec2::splat(20.)
        } else {
            Vec2::new(48., 20.)
        };
        drag_pointer(&ctx, &mut app, corner, corner + delta);
        let editor = app.editor.as_mut().unwrap();
        let added = editor.added(0);
        for (index, item) in added.iter().enumerate() {
            let r = item.rect();
            assert!((r[0] - (130. + 105. * index as f64)).abs() < 0.2, "{r:?}");
            assert!((r[2] - r[0] - 75.).abs() < 0.2, "{r:?}");
            assert!((r[3] - 425.).abs() < 0.2, "{r:?}");
        }
        editor.undo().unwrap();
        assert_eq!(editor.bytes.as_slice(), original.as_slice());
    }
}

#[test]
fn image_movement_uses_a_cross_and_preserves_resize_cursors_and_margin_arrow() {
    for tool in [Tool::Edit, Tool::Move] {
        let (ctx, mut app) = setup();
        app.set_workspace(&ctx, Workspace::Edit);
        app.set_tool(&ctx, tool);
        app.fit = Fit::Manual;
        app.zoom = 0.8;
        let png = pdfnorris::ocr::encode_png(&[220, 40, 30, 255].repeat(20 * 20), 20, 20).unwrap();
        app.editor
            .as_mut()
            .unwrap()
            .image_bytes(0, [100., 350., 400., 550.], "test.png", &png, None)
            .unwrap();
        app.refresh(0);
        app.selected = app.selection_for(0, Target::Added(0));
        for _ in 0..2 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let p = &app.editor.as_ref().unwrap().info.pages[0];
        let r = app.selected.as_ref().unwrap().view_rect(p);
        let corner = sheet_origin(&app) + r.min.to_vec2() * app.zoom;
        let output = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(corner)]);
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::ResizeNwSe,
            "{tool:?}"
        );
        let center = sheet_origin(&app) + r.center().to_vec2() * app.zoom;
        let output = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(center)]);
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::Move,
            "{tool:?}"
        );
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(center, egui::PointerButton::Primary, true)],
        );
        let end = center + Vec2::new(50., 30.);
        let output = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(end)]);
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::Move,
            "{tool:?}"
        );
        input_frame(
            &ctx,
            &mut app,
            vec![pointer_button(end, egui::PointerButton::Primary, false)],
        );
        let margin = app.canvas.min + Vec2::new(1., 3.);
        let output = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(margin)]);
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::Default,
            "{tool:?}"
        );
    }
}

fn page_transfer_setup(mode: Workspace) -> (egui::Context, App, Arc<Vec<u8>>, Arc<Vec<u8>>) {
    let (ctx, mut app) = page_test_setup(mode);
    app.editor.as_mut().unwrap().path = Some(PathBuf::from("depart.pdf"));
    let source = app.editor.as_ref().unwrap().bytes.clone();
    let doc =
        pdfcraft_create::from_text("Destination", "Voisin intact", (595., 842.), 14.).unwrap();
    let mut editor =
        Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap();
    editor.path = Some(PathBuf::from("arrivee.pdf"));
    let destination = editor.bytes.clone();
    app.insert_document(editor);
    app.set_workspace(&ctx, mode);
    assert!(app.activate_document(0));
    app.page_selection.replace([0, 2]);
    (ctx, app, source, destination)
}
fn named_position(ctx: &egui::Context, app: &mut App, label: &str) -> Pos2 {
    let out = input_frame(ctx, app, vec![]);
    let bounds = out
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(label))
        .unwrap_or_else(|| panic!("Missing {label}"))
        .1
        .bounds()
        .unwrap();
    Pos2::new(
        (bounds.x0 + bounds.x1) as f32 / 2.,
        (bounds.y0 + bounds.y1) as f32 / 2.,
    )
}
#[test]
fn dragging_pages_to_another_pdf_tab_copies_the_group_in_all_workspaces_and_undoes() {
    for mode in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
        let (ctx, mut app, source, destination) = page_transfer_setup(mode);
        let tab = named_position(&ctx, &mut app, "arrivee.pdf");
        let start = page_test_position(&ctx, &mut app, 0);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(start), button(start, true)],
        );
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(start + Vec2::new(20., 15.))],
        );
        assert_eq!(app.page_drag, Some(0));
        let out = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(tab)]);
        assert_eq!(app.page_drop_document, Some(1));
        assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Copy);
        assert_eq!(
            app.active_document, 0,
            "Hover must not change tabs or lose the drag"
        );
        assert_eq!(app.editor.as_ref().unwrap().bytes, source);
        input_frame(&ctx, &mut app, vec![button(tab, false)]);
        assert_eq!(app.active_document, 1);
        assert!(app.page_drag.is_none());
        assert!(app.tab_drag.is_none());
        assert_eq!(app.selected_pages(), vec![1, 2]);
        let editor = app.editor.as_ref().unwrap();
        assert_eq!(editor.info.pages.len(), 3);
        assert!(
            editor
                .text(0)
                .unwrap()
                .plain_text()
                .contains("Voisin intact")
        );
        assert!(editor.text(1).unwrap().plain_text().contains("Page test 0"));
        assert!(editor.text(2).unwrap().plain_text().contains("Page test 2"));
        let reopened = Editor::from_bytes((*editor.bytes).clone()).unwrap();
        assert_eq!(reopened.info.pages.len(), 3);
        assert!(
            reopened
                .text(2)
                .unwrap()
                .plain_text()
                .contains("Page test 2")
        );
        app.undo_redo(false);
        assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
        assert!(!app.editor.as_ref().unwrap().can_undo());
        app.undo_redo(true);
        assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 3);
        assert!(app.activate_document(0));
        assert_eq!(app.editor.as_ref().unwrap().bytes, source);
        assert!(!app.editor.as_ref().unwrap().can_undo());
        assert!(
            app.page_drag.is_none(),
            "The source session must not retain a phantom drag"
        );
    }
}
#[test]
fn escape_and_drops_outside_other_tabs_leave_both_pdfs_unchanged() {
    for cancel in [true, false] {
        let (ctx, mut app, source, destination) = page_transfer_setup(Workspace::Edit);
        let tab = named_position(&ctx, &mut app, "arrivee.pdf");
        let start = page_test_position(&ctx, &mut app, 0);
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(start),
                egui::Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(start + Vec2::new(20., 15.))],
        );
        input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(tab)]);
        if cancel {
            input_frame(
                &ctx,
                &mut app,
                vec![egui::Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        let outside = if cancel { tab } else { app.canvas.center() };
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(outside),
                egui::Event::PointerButton {
                    pos: outside,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        assert_eq!(app.editor.as_ref().unwrap().bytes, source);
        assert!(app.page_drag.is_none());
        assert!(app.activate_document(1));
        assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
    }
}
#[test]
fn page_context_menu_copies_selected_pages_to_a_named_open_pdf() {
    let (ctx, mut app, source, _) = page_transfer_setup(Workspace::Edit);
    let pos = page_test_position(&ctx, &mut app, 0);
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    click_named_control(&ctx, &mut app, "Copier vers un autre PDF ⏵");
    click_named_control(&ctx, &mut app, "Copier dans arrivee.pdf");
    assert_eq!(app.active_document, 1);
    assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 3);
    assert!(app.activate_document(0));
    assert_eq!(app.editor.as_ref().unwrap().bytes, source);
}

fn hovered_transfer_setup(
    mode: Workspace,
) -> (egui::Context, App, Arc<Vec<u8>>, Arc<Vec<u8>>, Pos2) {
    let (ctx, mut app, source, _) = page_transfer_setup(mode);
    assert!(app.activate_document(1));
    let mut doc = pdfcraft_create::blank(420., 595., 3).unwrap();
    for page in 0..3 {
        pdfcraft_edit::add_content(
            &mut doc,
            page,
            &Content::Text(AddedText {
                rect: [20., 30., 300., 65.],
                text: format!("Destination {page}"),
                ..Default::default()
            }),
        )
        .unwrap();
    }
    let mut editor =
        Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap()).unwrap();
    editor.path = Some(PathBuf::from("arrivee.pdf"));
    let destination = editor.bytes.clone();
    app.raster.document(editor.bytes.clone(), true, None);
    app.editor = Some(editor);
    assert!(app.activate_document(0));
    let tab = named_position(&ctx, &mut app, "arrivee.pdf");
    let start = page_test_position(&ctx, &mut app, 0);
    input_frame(
        &ctx,
        &mut app,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(start + Vec2::new(20., 15.))],
    );
    input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(tab)]);
    let now = ctx.input(|i| i.time);
    let mut out = ctx.run_ui(
        egui::RawInput {
            time: Some(now + 0.6),
            events: vec![egui::Event::PointerMoved(tab)],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(app.active_document, 1);
    assert!(app.foreign_page_drag());
    assert!(app.page_drag.is_some());
    assert_eq!(
        app.editor.as_ref().unwrap().bytes,
        destination,
        "Hover must not insert pages"
    );
    (ctx, app, source, destination, tab)
}
#[test]
fn hovering_a_tab_keeps_pages_in_hand_then_inserts_at_the_visible_boundary() {
    for mode in [Workspace::Read, Workspace::Edit, Workspace::Pages] {
        let (ctx, mut app, source, destination, _) = hovered_transfer_setup(mode);
        let center = page_test_position(&ctx, &mut app, 1);
        let pos = center
            - if mode == Workspace::Pages {
                Vec2::new(35., 0.)
            } else {
                Vec2::new(0., 25.)
            };
        let out = input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(pos)]);
        assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Copy);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape,
            egui::epaint::Shape::LineSegment { stroke, .. } if stroke.width == 4. && stroke.color == icons::ACCENT
        )), "The insertion boundary must be visibly painted");
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(app.page_drag.is_none());
        assert!(app.page_transfer.is_none());
        let editor = app.editor.as_ref().unwrap();
        let text: Vec<_> = (0..5)
            .map(|p| editor.text(p).unwrap().plain_text())
            .collect();
        for (i, expected) in [
            "Destination 0",
            "Page test 0",
            "Page test 2",
            "Destination 1",
            "Destination 2",
        ]
        .iter()
        .enumerate()
        {
            assert!(text[i].contains(expected), "Page {i}: {:?}", text[i]);
        }
        assert_eq!(app.selected_pages(), vec![1, 2]);
        let reopened = Editor::from_bytes((*editor.bytes).clone()).unwrap();
        assert!(
            reopened
                .text(3)
                .unwrap()
                .plain_text()
                .contains("Destination 1")
        );
        app.undo_redo(false);
        assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
        app.undo_redo(true);
        assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 5);
        assert!(app.activate_document(0));
        assert_eq!(app.editor.as_ref().unwrap().bytes, source);
        assert!(!app.editor.as_ref().unwrap().can_undo());
    }
}
#[test]
fn cancelling_after_hovering_another_pdf_returns_to_the_source_without_mutation() {
    for (escape, reorder) in [(true, false), (false, false), (true, true)] {
        let (ctx, mut app, source, destination, _) = hovered_transfer_setup(Workspace::Edit);
        if reorder {
            app.move_document_tab(0, 1);
        }
        if escape {
            input_frame(
                &ctx,
                &mut app,
                vec![egui::Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        let outside = app.canvas.center();
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(outside),
                egui::Event::PointerButton {
                    pos: outside,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        assert_eq!(app.active_document, usize::from(reorder));
        assert!(app.page_transfer.is_none());
        assert!(app.page_drag.is_none());
        assert_eq!(app.editor.as_ref().unwrap().bytes, source);
        assert!(app.activate_document(usize::from(!reorder)));
        assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
        assert!(!app.editor.as_ref().unwrap().can_undo());
    }
}

#[test]
fn edit_objects_are_quiet_until_hover_and_remain_discoverable_and_selectable() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.tool = Tool::Edit;
    app.fit = Fit::Manual;
    app.zoom = 0.7;
    app.thumbnails = false;
    let idle = input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(Pos2::new(10., 680.))],
    );
    let quiet = Color32::from_rgba_unmultiplied(48, 94, 245, 75);
    let outlines = |out: &egui::FullOutput| {
        out.shapes
            .iter()
            .filter(|s| matches!(&s.shape, egui::epaint::Shape::Rect(r) if r.stroke.color == quiet))
            .count()
    };
    assert_eq!(
        outlines(&idle),
        0,
        "Unselected paragraphs must not all be outlined"
    );
    let sheet = idle
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::epaint::Shape::Rect(r)
                if r.fill == Color32::WHITE
                    && (r.rect.width() - 595. * app.zoom).abs() < 0.5
                    && (r.rect.height() - 842. * app.zoom).abs() < 0.5 =>
            {
                Some(r.rect)
            }
            _ => None,
        })
        .unwrap();
    let selection = app.selection_for(0, Target::Block(0)).unwrap();
    let center = selection
        .view_rect(&app.editor.as_ref().unwrap().info.pages[0])
        .center();
    let pos = sheet.min + center.to_vec2() * app.zoom;
    input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(pos)]);
    let hovered = input_frame(&ctx, &mut app, vec![]);
    assert_eq!(
        outlines(&hovered),
        1,
        "Only the object under the pointer is hinted"
    );
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    assert!(
        app.selected.is_some() || app.inline.is_some(),
        "Hover discovery must lead to a working selection"
    );
    let selected = input_frame(&ctx, &mut app, vec![]);
    assert_eq!(
        outlines(&selected),
        0,
        "The selected object has its stronger controls instead of a duplicate hint"
    );
    assert!(
        selected.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Path(path) if path.closed && path.points.len() == 4 && path.stroke.width >= 1.3
        )),
        "Selected objects keep a clear outline"
    );
}

#[test]
fn hovering_and_escape_preserve_the_destination_text_draft_and_styles() {
    let (ctx, mut app, source, destination) = page_transfer_setup(Workspace::Edit);
    app.activate_unchecked(1);
    app.tool = Tool::Edit;
    app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
    let inline = app.inline.as_mut().unwrap();
    inline.selection.draft.push_str(" brouillon conservé");
    inline.selection.size = 19.;
    inline.selection.line_spacing = Some(1.5);
    let draft = inline.selection.draft.clone();
    app.activate_unchecked(0);
    let tab = named_position(&ctx, &mut app, "arrivee.pdf");
    let start = page_test_position(&ctx, &mut app, 0);
    input_frame(
        &ctx,
        &mut app,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(start + Vec2::new(20., 15.))],
    );
    input_frame(&ctx, &mut app, vec![egui::Event::PointerMoved(tab)]);
    let now = ctx.input(|i| i.time);
    let mut out = ctx.run_ui(
        egui::RawInput {
            time: Some(now + 0.6),
            events: vec![egui::Event::PointerMoved(tab)],
            ..Default::default()
        },
        |ui| app.frame_ui(ui),
    );
    out.textures_delta.clear();
    assert_eq!(app.active_document, 1);
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(app.active_document, 0);
    assert_eq!(app.editor.as_ref().unwrap().bytes, source);
    app.activate_unchecked(1);
    let inline = app.inline.as_ref().unwrap();
    assert_eq!(inline.selection.draft, draft);
    assert_eq!(inline.selection.size, 19.);
    assert_eq!(inline.selection.line_spacing, Some(1.5));
    assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
    assert!(!app.editor.as_ref().unwrap().can_undo());
}

#[test]
fn fitted_page_edges_remain_visible_through_text_panel_collapse_and_expand_at_three_widths() {
    fn check(ctx: &egui::Context, app: &mut App) -> f32 {
        input_frame(ctx, app, vec![]);
        let out = input_frame(ctx, app, vec![]);
        let page = &app.editor.as_ref().unwrap().info.pages[0];
        let size = Vec2::new(page.width, page.height) * app.zoom;
        let (sheet, clip) = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::epaint::Shape::Rect(r)
                    if r.fill == Color32::WHITE
                        && (r.rect.width() - size.x).abs() < 0.5
                        && (r.rect.height() - size.y).abs() < 0.5 =>
                {
                    Some((r.rect, s.clip_rect))
                }
                _ => None,
            })
            .expect("PDF page must be painted");
        assert!(
            sheet.left() >= clip.left() - 0.5 && sheet.right() <= clip.right() + 0.5,
            "Page edges {:?} must fit its actual painter clip {:?}",
            sheet,
            clip
        );
        assert_eq!(app.scroll_offset.x, 0.);
        app.zoom
    }
    for width in [760., 1080., 1280.] {
        for fit in [Fit::Width, Fit::Page] {
            let (ctx, mut app) = setup();
            ctx.enable_accesskit();
            app.set_workspace(&ctx, Workspace::Edit);
            app.set_tool(&ctx, Tool::Edit);
            app.fit = fit;
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 720.))),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            let full_zoom = check(&ctx, &mut app);
            app.begin_text(&ctx, app.selection_for(0, Target::Block(0)).unwrap());
            let panel_zoom = check(&ctx, &mut app);
            assert!(app.right_rect.is_positive());
            assert!(panel_zoom <= full_zoom);
            if matches!(fit, Fit::Width) {
                assert!(panel_zoom < full_zoom);
            }
            for _ in 0..2 {
                click_named_control(&ctx, &mut app, "Replier les réglages");
                let collapsed_zoom = check(&ctx, &mut app);
                assert!(collapsed_zoom >= panel_zoom);
                click_named_control(&ctx, &mut app, "Déplier les réglages");
                assert!((check(&ctx, &mut app) - panel_zoom).abs() < 0.001);
            }
        }
    }
}

#[test]
fn pdfnorris_welcome_identity_and_open_button_fit_small_and_large_windows() {
    for (width, height) in [(760., 540.), (1080., 720.)] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = App::from_context(&ctx, None);
        let mut output = None;
        for _ in 0..3 {
            let mut frame = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            frame.textures_delta.clear();
            output = Some(frame);
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let decoded = loop {
            let result = ctx.try_load_image("bytes://pdfnorris-welcome.png", Default::default());
            if matches!(result, Ok(egui::load::ImagePoll::Pending { .. }))
                && std::time::Instant::now() < deadline
            {
                std::thread::sleep(std::time::Duration::from_millis(10));
                continue;
            }
            break result;
        };
        match decoded {
            Ok(egui::load::ImagePoll::Ready { image }) => {
                assert_eq!(image.size, [1448, 1086]);
                assert!(
                    image.pixels.iter().any(|p| p.a() == 0),
                    "Logo retains transparency"
                );
            }
            Err(error) => panic!("Welcome PNG decode failed: {error}"),
            _ => panic!("Welcome PNG decoding is pending"),
        }
        let output = output.unwrap();
        let nodes = &output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes;
        let signature = nodes
            .iter()
            .find(|(_, n)| {
                n.label().or(n.value()).is_some_and(|s| {
                    s.contains(pdfnorris::APP_NAME) && s.contains(pdfnorris::SLOGAN)
                })
            })
            .expect("Welcome logo remains accessible")
            .1
            .bounds()
            .unwrap();
        assert!(((signature.x0 + signature.x1) / 2. - f64::from(app.canvas.center().x)).abs() < 2.);
        assert!(signature.y0 < f64::from(app.canvas.top()) + 30.);
        assert!(
            ((signature.x1 - signature.x0) / (signature.y1 - signature.y0) - 4. / (3. * 0.84))
                .abs()
                < 0.01
        );
        let slogan = nodes
            .iter()
            .find(|(_, n)| n.label().or(n.value()) == Some("« Aucun PDF ne lui résiste. »"))
            .and_then(|(_, n)| n.bounds())
            .expect("The slogan is drawn below the artwork");
        assert!(slogan.y0 >= signature.y1 - 1.);
        assert!(!nodes.iter().any(|(_, n)| matches!(
            n.label().or(n.value()),
            Some("Un logiciel de la suite Ergonatus" | "V1.00")
        )));
        let heading = nodes
            .iter()
            .find(|(_, n)| n.label().or(n.value()) == Some("Ouvrir un document PDF"))
            .unwrap()
            .1
            .bounds()
            .unwrap();
        assert!(((heading.x0 + heading.x1) / 2. - f64::from(app.canvas.center().x)).abs() < 20.);
        assert!(((heading.y0 + heading.y1) / 2. - f64::from(app.canvas.center().y)).abs() < 40.);
        assert!(!app.work.show_recovery);
        assert!(
            !nodes
                .iter()
                .any(|(_, n)| n.label() == Some("Aide et raccourcis · F1"))
        );
        let button = nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Choisir un fichier…"))
            .expect("Open command stays discoverable")
            .1
            .bounds()
            .unwrap();
        assert!(
            button.y0 >= 0. && button.y1 <= f64::from(height),
            "Open button must stay visible at {width}x{height}: {button:?}"
        );
    }
}

#[test]
fn middle_button_temporarily_pans_without_changing_tools_or_document() {
    for (tool, zoom) in [
        Tool::Select,
        Tool::Hand,
        Tool::Move,
        Tool::Edit,
        Tool::Text,
        Tool::Image,
        Tool::Draw,
        Tool::Highlight,
        Tool::Comment,
    ]
    .into_iter()
    .flat_map(|tool| [0.5, 2.].map(|zoom| (tool, zoom)))
    {
        let (ctx, mut app) = setup();
        app.fit = Fit::Manual;
        app.zoom = zoom;
        app.thumbnails = false;
        app.scroll_offset = Vec2::new(150., 200.);
        app.workspace = Workspace::Edit;
        app.tool = tool;
        for _ in 0..2 {
            let mut out = ctx.run_ui(Default::default(), |ui| app.frame_ui(ui));
            out.textures_delta.clear();
        }
        let before = app.editor.as_ref().unwrap().bytes.clone();
        let offset = app.scroll_offset;
        let start = app.canvas.center();
        let end = start - Vec2::new(70., 95.);
        for (stage, events) in [
            vec![
                egui::Event::PointerMoved(start),
                egui::Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Middle,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![egui::Event::PointerMoved(end)],
            vec![egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Middle,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        ]
        .into_iter()
        .enumerate()
        {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            if stage == 1 {
                assert!(
                    (app.scroll_offset.x - app.pan_margin.x - offset.x - 70.).abs() < 1.,
                    "Horizontal pan: {:?}",
                    app.scroll_offset
                );
                assert!(
                    (app.scroll_offset.y - app.pan_margin.y - offset.y - 95.).abs() < 1.,
                    "Vertical pan: {:?}",
                    app.scroll_offset
                );
                assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Grabbing);
            }
        }
        assert_eq!(app.editor.as_ref().unwrap().bytes, before);
        assert!(app.selected.is_none() && app.text_selection.is_none());
        assert!(!app.editor.as_ref().unwrap().can_undo());

        assert!(app.tool == tool, "Middle pan preserves the active tool");
    }
}

#[test]
fn single_page_centers_vertically_only_when_it_fits_the_canvas() {
    for count in [1, 2] {
        for zoom in [0.5, 2.] {
            let (ctx, mut app) = setup();
            let doc = pdfcraft_create::blank(842., 595., count).unwrap();
            app.editor = Some(
                Editor::from_bytes(pdfcraft_cos::write_full(&doc, &Default::default()).unwrap())
                    .unwrap(),
            );
            app.fit = Fit::Manual;
            app.zoom = zoom;
            app.jump = None;
            let mut output = input_frame(&ctx, &mut app, vec![]);
            for _ in 0..2 {
                output = input_frame(&ctx, &mut app, vec![]);
            }
            let rect = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.fill == Color32::WHITE
                            && (r.rect.width() - 842. * zoom).abs() < 1.
                            && (r.rect.height() - 595. * zoom).abs() < 1. =>
                    {
                        Some(r.rect)
                    }
                    _ => None,
                })
                .expect("Rendered PDF page");
            if count == 1 && 595. * zoom < app.canvas.height() {
                assert!((rect.center().y - app.canvas.center().y).abs() < 1.);
            } else {
                assert!((rect.top() - app.canvas.top()).abs() < 1.);
            }
        }
    }
}

#[test]
fn drawn_table_cells_accept_independent_editable_text_and_survive_reopening() {
    use pdfnorris::drawing::{Drawing, Kind};
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.tool = Tool::Draw;
    app.fit = Fit::Manual;
    app.zoom = 0.75;
    let p = app.editor.as_ref().unwrap().info.pages[0].clone();
    let table = Drawing::from_view(
        &p,
        Kind::Table,
        [70., 100.],
        [470., 300.],
        1.5,
        [0.; 3],
        2,
        2,
    );
    app.editor.as_mut().unwrap().add_drawing(0, table).unwrap();
    app.refresh(0);
    for (point, text) in [
        (Vec2::new(170., 150.), "Cellule une"),
        (Vec2::new(370., 250.), "Cellule quatre"),
    ] {
        for _ in 0..3 {
            input_frame(&ctx, &mut app, vec![]);
        }
        let at = sheet_origin(&app) + point * app.zoom;
        for _ in 0..1 {
            input_frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(at),
                    pointer_button(at, egui::PointerButton::Primary, true),
                ],
            );
            input_frame(
                &ctx,
                &mut app,
                vec![pointer_button(at, egui::PointerButton::Primary, false)],
            );
        }
        assert!(
            app.inline.is_some(),
            "Cell double-click opens text editor: {:?}, point={point:?}, tool={:?}, tables={:?}",
            app.message,
            app.tool,
            app.editor
                .as_ref()
                .unwrap()
                .drawings(0)
                .unwrap()
                .iter()
                .map(|i| i.drawing.kind)
                .collect::<Vec<_>>()
        );
        for _ in 0..200 {
            input_frame(&ctx, &mut app, vec![]);
            if app
                .inline
                .as_ref()
                .is_some_and(|i| i.screen.is_positive() && !i.focus)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        input_frame(&ctx, &mut app, vec![egui::Event::Text(text.into())]);
        assert!(
            app.inline.as_ref().unwrap().selection.draft.contains(text),
            "Typing must reach the cell: {:?}",
            app.inline.as_ref().unwrap().selection.draft
        );
        assert!(app.finish_text(), "{:?}", app.message);
    }
    let reopened = Editor::from_bytes(app.editor.as_ref().unwrap().bytes.as_ref().clone()).unwrap();
    let text = reopened.text(0).unwrap().plain_text();
    assert!(
        text.contains("Cellule une") && text.contains("Cellule quatre"),
        "{text}"
    );
    assert!(
        reopened
            .drawings(0)
            .unwrap()
            .iter()
            .any(|i| i.drawing.kind == Kind::Table)
    );
}

#[test]
fn closing_a_dirty_tab_uses_the_app_dialog_and_cancel_preserves_the_document() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.documents = vec![None];
    app.editor.as_mut().unwrap().insert_blank_after(0).unwrap();
    let bytes = app.editor.as_ref().unwrap().bytes.clone();
    app.close_document(0);
    assert!(app.work.discard_dialog && app.editor.is_some());
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_named_control(&ctx, &mut app, "Annuler");
    assert!(!app.work.discard_dialog);
    assert_eq!(app.editor.as_ref().unwrap().bytes, bytes);
    app.close_document(0);
    input_frame(&ctx, &mut app, vec![]);
    click_named_control(&ctx, &mut app, "Ne pas enregistrer");
    assert!(app.editor.is_none() && app.documents.is_empty());
}

#[test]
fn app_close_dialog_saves_before_finishing_exit() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let dir = tempfile::tempdir_in("test-output").unwrap();
    let path = dir.path().join("confirmed-save.pdf");
    app.editor.as_mut().unwrap().path = Some(path.clone());
    app.editor.as_mut().unwrap().insert_blank_after(0).unwrap();
    app.documents = vec![None];
    app.request_exit(&ctx);
    assert!(app.work.discard_dialog && !app.close_confirmed);
    input_frame(&ctx, &mut app, vec![]);
    click_named_control(&ctx, &mut app, "Enregistrer");
    for _ in 0..400 {
        input_frame(&ctx, &mut app, vec![]);
        if app.close_confirmed {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(app.close_confirmed, "{:?}", app.message);
    assert_eq!(Editor::open(&path).unwrap().info.pages.len(), 2);
}

#[test]
fn app_close_dialog_prompts_each_dirty_tab_once() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.documents = vec![None];
    app.editor.as_mut().unwrap().insert_blank_after(0).unwrap();
    let bytes = app.editor.as_ref().unwrap().bytes.as_ref().clone();
    app.insert_document(Editor::from_bytes(bytes).unwrap());
    app.editor.as_mut().unwrap().insert_blank_after(0).unwrap();
    app.request_exit(&ctx);
    assert!(app.work.discard_dialog);
    input_frame(&ctx, &mut app, vec![]);
    click_named_control(&ctx, &mut app, "Ne pas enregistrer");
    assert!(app.work.discard_dialog && !app.close_confirmed);
    input_frame(&ctx, &mut app, vec![]);
    click_named_control(&ctx, &mut app, "Ne pas enregistrer");
    assert!(app.close_confirmed && !app.work.discard_dialog);
}

#[test]
fn native_middle_hook_moves_a_fitting_page_without_delivering_clicks_to_widgets() {
    let (ctx, mut app) = setup();
    app.workspace = Workspace::Edit;
    app.tool = Tool::Edit;
    app.fit = Fit::Manual;
    app.zoom = 0.5;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    let start = app.canvas.center();
    let before = app.editor.as_ref().unwrap().bytes.clone();
    let mut press = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(start),
            pointer_button(start, egui::PointerButton::Middle, true),
        ],
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut app, &ctx, &mut press);
    assert!(!press.events.iter().any(|e| matches!(
        e,
        egui::Event::PointerButton {
            button: egui::PointerButton::Middle,
            ..
        }
    )));
    input_frame(&ctx, &mut app, press.events);
    let origin = sheet_origin(&app);
    let end = start + Vec2::new(72., 55.);
    let mut movement = egui::RawInput {
        events: vec![egui::Event::PointerMoved(end)],
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut app, &ctx, &mut movement);
    let output = input_frame(&ctx, &mut app, movement.events);
    assert_eq!(
        output.platform_output.cursor_icon,
        egui::CursorIcon::Grabbing
    );
    assert!((sheet_origin(&app) - origin - Vec2::new(72., 55.)).length() < 1.);
    let mut release = egui::RawInput {
        events: vec![pointer_button(end, egui::PointerButton::Middle, false)],
        ..Default::default()
    };
    eframe::App::raw_input_hook(&mut app, &ctx, &mut release);
    input_frame(&ctx, &mut app, release.events);
    assert!(!app.middle_panning && !app.middle_input.down);
    assert_eq!(app.editor.as_ref().unwrap().bytes, before);
    assert!(app.tool == Tool::Edit);
}

#[test]
fn fullscreen_hover_controls_do_not_resize_or_zoom_the_document_and_exit_safely() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let frame = |app: &mut App, p: Pos2| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1080., 720.))),
                events: vec![egui::Event::PointerMoved(p)],
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        out
    };
    app.set_fullscreen(&ctx, true);
    assert!(app.fullscreen.active);
    for _ in 0..3 {
        frame(&mut app, Pos2::new(500., 350.));
    }
    let canvas = app.canvas;
    let zoom = app.zoom;
    assert!(!app.fullscreen.top_visible && !app.fullscreen.zoom_visible);
    assert!(!app.right_rect.is_positive());
    assert!(canvas.width() > 1000.);
    for p in [
        Pos2::new(500., 3.),
        Pos2::new(500., 30.),
        Pos2::new(4., 350.),
    ] {
        for _ in 0..3 {
            frame(&mut app, p);
        }
        assert_eq!(app.canvas, canvas);
        assert!((app.zoom - zoom).abs() < 0.001);
    }
    assert!(app.fullscreen.zoom_visible);
    frame(&mut app, Pos2::new(500., 350.));
    assert!(!app.fullscreen.zoom_visible);
    click_named_control(&ctx, &mut app, "Quitter le plein écran · Échap");
    assert!(!app.fullscreen.active);
    assert!(!app.close_confirmed);
    assert!(app.editor.is_some());
}

#[test]
fn fullscreen_keyboard_and_document_switch_keep_reading_mode() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.editor.as_mut().unwrap().path = Some(PathBuf::from("Premier.pdf"));
    app.documents.clear();
    let original = app.editor.take().unwrap();
    app.insert_document(original);
    let bytes = app.editor.as_ref().unwrap().bytes.clone();
    app.insert_document(Editor::from_bytes(bytes.to_vec()).unwrap());
    app.editor.as_mut().unwrap().path = Some(PathBuf::from("Second.pdf"));
    app.set_workspace(&ctx, Workspace::Edit);
    app.set_fullscreen(&ctx, true);
    assert!(app.workspace == Workspace::Read && app.tool == Tool::Hand);
    for _ in 0..3 {
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(Pos2::new(500., 3.))],
        );
    }
    click_named_control(&ctx, &mut app, "Premier.pdf");
    assert_eq!(app.active_document, 0);
    assert!(app.tool == Tool::Hand);
    click_named_control(&ctx, &mut app, "Second.pdf");
    assert_eq!(app.active_document, 1);
    assert!(app.tool == Tool::Hand);
    let key = |key, modifiers| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    input_frame(&ctx, &mut app, vec![key(Key::Tab, Modifiers::CTRL)]);
    assert_eq!(app.active_document, 0);
    assert!(app.fullscreen.active && app.workspace == Workspace::Read && app.tool == Tool::Hand);
    input_frame(&ctx, &mut app, vec![key(Key::Escape, Modifiers::NONE)]);
    assert!(!app.fullscreen.active);
    assert!(!app.close_confirmed);
    input_frame(&ctx, &mut app, vec![key(Key::F11, Modifiers::NONE)]);
    assert!(app.fullscreen.active);
}

#[test]
fn fullscreen_vertical_slider_changes_only_the_view_and_retracts_after_drag() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.set_fullscreen(&ctx, true);
    let original = app.editor.as_ref().unwrap().bytes.clone();
    for _ in 0..3 {
        input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(Pos2::new(3., 300.))],
        );
    }
    let out = input_frame(&ctx, &mut app, vec![]);
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    let bounds = nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Zoom du PDF"))
        .expect("The zoom slider must have an accessible label")
        .1
        .bounds()
        .unwrap();
    let old_zoom = app.zoom;
    let point = Pos2::new(((bounds.x0 + bounds.x1) / 2.) as f32, bounds.y0 as f32 + 4.);
    for pressed in [true, false] {
        input_frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    assert!(app.zoom > old_zoom);
    assert!(app.fit == Fit::Manual);
    assert_eq!(app.editor.as_ref().unwrap().bytes, original);
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(Pos2::new(500., 350.))],
    );
    input_frame(&ctx, &mut app, vec![]);
    assert!(!app.fullscreen.zoom_visible);
}

#[test]
fn interface_size_is_separate_from_pdf_zoom_and_preferences_are_saved_atomically() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("preferences/interface.json");
    app.interface_preferences = Some(path.clone());
    app.fit = Fit::Manual;
    app.zoom = 0.8;
    let bytes = app.editor.as_ref().unwrap().bytes.clone();
    app.work.help_open = true;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_named_control(&ctx, &mut app, "Grande");
    assert!(app.interface_size == accessibility::InterfaceSize::Large);
    assert_eq!(app.zoom, 0.8);
    assert_eq!(app.editor.as_ref().unwrap().bytes, bytes);
    let stored: accessibility::InterfaceSize =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert!(stored == accessibility::InterfaceSize::Large);
}

#[test]
fn recovery_is_available_only_when_requested_and_tab_closures_name_the_document() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.editor.as_mut().unwrap().path = Some(PathBuf::from("Exemple.pdf"));
    let editor = app.editor.take().unwrap();
    app.documents.clear();
    app.insert_document(editor);
    let bytes = app.editor.as_ref().unwrap().bytes.clone();
    app.work.journal.entries.push(pdfnorris::recovery::Entry {
        pdf: PathBuf::from("test-output/checkpoint-test.pdf"),
        metadata: pdfnorris::recovery::Metadata {
            name: "Exemple.pdf".into(),
            draft: String::new(),
            state: None,
            checkpoint: None,
        },
    });
    let out = input_frame(&ctx, &mut app, vec![]);
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, n)| n.label() == Some("Fermer Exemple.pdf"))
    );
    assert!(!app.work.show_recovery);
    app.work.help_open = true;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_named_control(&ctx, &mut app, "Reprendre un document");
    assert!(app.work.show_recovery);
    assert!(!app.work.help_open);
    assert_eq!(app.editor.as_ref().unwrap().bytes, bytes);
}

#[test]
fn help_close_control_stays_inside_compact_windows() {
    for size in [
        Vec2::new(760., 540.),
        Vec2::new(640., 360.),
        Vec2::new(426., 240.),
    ] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.work.help_open = true;
        let mut last = None;
        for _ in 0..4 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            last = out.platform_output.accesskit_update;
        }
        let update = last.unwrap();
        let bounds = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Fermer l’aide"))
            .expect("The close command must remain accessible")
            .1
            .bounds()
            .unwrap();
        assert!(
            bounds.x0 >= 0.
                && bounds.x1 <= f64::from(size.x)
                && bounds.y0 >= 0.
                && bounds.y1 <= f64::from(size.y),
            "Close control outside {size:?}: {bounds:?}"
        );
    }
}

#[test]
fn brand_opens_help_and_close_preserves_the_document() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let original = app.editor.as_ref().unwrap().bytes.clone();
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_named_control(&ctx, &mut app, "Aide et réglages · F1");
    assert!(app.work.help_open);
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_named_control(&ctx, &mut app, "Fermer l’aide");
    assert!(!app.work.help_open);
    assert_eq!(app.editor.as_ref().unwrap().bytes, original);
    input_frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: Key::F1,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(app.work.help_open);
}

#[test]
fn dismissing_document_resume_keeps_the_checkpoint_and_current_pdf() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let original = app.editor.as_ref().unwrap().bytes.clone();
    app.work.journal.entries.push(pdfnorris::recovery::Entry {
        pdf: PathBuf::from("test-output/checkpoint-test.pdf"),
        metadata: pdfnorris::recovery::Metadata {
            name: "Exemple.pdf".into(),
            draft: String::new(),
            state: None,
            checkpoint: None,
        },
    });
    app.work.show_recovery = true;
    for _ in 0..3 {
        input_frame(&ctx, &mut app, vec![]);
    }
    click_named_control(&ctx, &mut app, "Fermer");
    assert!(!app.work.show_recovery);
    assert_eq!(app.work.journal.entries.len(), 1);
    assert!(app.work.opening.is_none());
    assert_eq!(app.editor.as_ref().unwrap().bytes, original);
}

#[test]
fn page_resolution_respects_the_graphics_limit_at_high_zoom() {
    let zoom = 1680.0 / 595.0;
    let scale = super::canvas::page_texture_scale(zoom, 842.0, 2048);
    assert!((842.0 * scale).ceil() <= 2048.0);
    assert_eq!(super::canvas::page_texture_scale(zoom, 842.0, 4096), zoom);
    assert!((14400.0 * super::canvas::page_texture_scale(4.0, 14400.0, 2048)).ceil() <= 2048.0);
}

#[test]
fn help_header_and_resume_action_keep_vertical_margins() {
    for size in [Vec2::new(1280., 720.), Vec2::new(1920., 1080.)] {
        let (ctx, mut app) = setup();
        ctx.enable_accesskit();
        app.work.help_open = true;
        app.work.journal.entries.push(pdfnorris::recovery::Entry {
            pdf: PathBuf::from("test-output/checkpoint-test.pdf"),
            metadata: pdfnorris::recovery::Metadata {
                name: "Exemple.pdf".into(),
                draft: String::new(),
                state: None,
                checkpoint: None,
            },
        });
        let mut update = None;
        for _ in 0..4 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            out.textures_delta.clear();
            update = out.platform_output.accesskit_update;
        }
        let update = update.unwrap();
        for label in ["Fermer l’aide", "Reprendre un document"] {
            let bounds = update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .expect("Help controls must remain available")
                .1
                .bounds()
                .unwrap();
            assert!(
                bounds.y0 >= 24. && bounds.y1 <= f64::from(size.y) - 24.,
                "{label}: {bounds:?}"
            );
        }
    }
}

#[test]
fn background_page_import_keeps_tab_identity_and_cancels_a_ready_result() {
    let (ctx, mut app) = setup();
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("source.pdf");
    let doc = pdfcraft_create::blank(200., 300., 2).unwrap();
    let original_source = pdfcraft_cos::write_full(&doc, &Default::default()).unwrap();
    std::fs::write(&source, &original_source).unwrap();
    let original = app.editor.take().unwrap();
    app.documents.clear();
    app.insert_document(original);
    let first = app.editor.as_ref().unwrap().bytes.clone();
    app.insert_document(Editor::from_bytes(first.as_ref().clone()).unwrap());
    let destination = app.editor.as_ref().unwrap().bytes.clone();
    app.set_workspace(&ctx, Workspace::Pages);
    for cancel in [true, false] {
        app.append_pdf_paths(std::slice::from_ref(&source));
        assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
        assert!(app.activate_document(0));
        for _ in 0..1000 {
            input_frame(&ctx, &mut app, vec![]);
            if app.page_import_target().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(app.page_import_target(), Some(1));
        assert_eq!(app.editor.as_ref().unwrap().bytes, first);
        assert!(app.activate_document(1));
        if cancel {
            app.cancel_page_import();
        }
        for _ in 0..1000 {
            input_frame(&ctx, &mut app, vec![]);
            if app.work.importing.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(app.work.importing.is_none());
        if cancel {
            assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
            assert!(!app.editor.as_ref().unwrap().can_undo());
        } else {
            assert_eq!(app.editor.as_ref().unwrap().info.pages.len(), 3);
            app.undo_redo(false);
            assert_eq!(app.editor.as_ref().unwrap().bytes, destination);
        }
    }
    assert_eq!(std::fs::read(source).unwrap(), original_source);
}

#[test]
fn language_picker_changes_the_main_accessible_controls_without_reopening_the_pdf() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    let original = app.editor.as_ref().unwrap().bytes.clone();
    click_named_control(&ctx, &mut app, "Paramètres");
    click_named_control(&ctx, &mut app, "Español");
    assert_eq!(app.locale, i18n::Locale::Spanish);
    p0_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
    let out = input_frame(&ctx, &mut app, vec![]);
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    assert!(nodes.iter().any(|(_, n)| n.label() == Some("Lectura")));
    assert_eq!(app.editor.as_ref().unwrap().bytes, original);
}

#[test]
fn localized_help_and_thumbnail_actions_work_in_all_five_languages() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    for locale in [
        i18n::Locale::French,
        i18n::Locale::English,
        i18n::Locale::Spanish,
        i18n::Locale::Italian,
        i18n::Locale::German,
    ] {
        app.locale = locale;
        app.work.help_open = true;
        let out = input_frame(&ctx, &mut app, vec![]);
        let tree = out.platform_output.accesskit_update.as_ref().unwrap();
        assert!(
            tree.nodes
                .iter()
                .any(|(_, node)| node.label() == Some(locale.text("Fermer l’aide")))
        );
        p0_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
        assert!(!app.work.help_open);
        for mode in [Workspace::Read, Workspace::Edit] {
            app.set_workspace(&ctx, mode);
            click_named_control(&ctx, &mut app, locale.text("Masquer les miniatures"));
            input_frame(&ctx, &mut app, vec![]);
            assert!(app.thumbnail_visible.is_empty());
            click_named_control(&ctx, &mut app, locale.text("Afficher les miniatures"));
            input_frame(&ctx, &mut app, vec![]);
            assert!(!app.thumbnail_visible.is_empty());
        }
    }
}

#[test]
fn localized_welcome_controls_fit_the_minimum_window() {
    for (locale, title, action) in [
        (
            i18n::Locale::English,
            "Open a PDF document",
            "Choose a file…",
        ),
        (
            i18n::Locale::Spanish,
            "Abrir un documento PDF",
            "Elegir un archivo…",
        ),
        (
            i18n::Locale::Italian,
            "Apri un documento PDF",
            "Scegli un file…",
        ),
        (
            i18n::Locale::German,
            "PDF-Dokument öffnen",
            "Datei auswählen…",
        ),
    ] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = App::from_context(&ctx, None);
        app.locale = locale;
        let mut output = None;
        for _ in 0..3 {
            let mut frame = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(760., 540.))),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            frame.textures_delta.clear();
            output = Some(frame);
        }
        let output = output.unwrap();
        let nodes = &output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes;
        for label in [title, action, locale.text("Paramètres")] {
            let rect = nodes
                .iter()
                .find(|(_, node)| node.label().or(node.value()) == Some(label))
                .and_then(|(_, node)| node.bounds())
                .unwrap_or_else(|| panic!("Missing accessible welcome control: {label}"));
            assert!(rect.x0 >= 0. && rect.x1 <= 760.);
            assert!(rect.y0 >= 0. && rect.y1 <= 540.);
        }
    }
}
#[test]
fn selected_diagonal_follows_the_segment_without_a_box() {
    use pdfnorris::drawing::{Drawing, Kind};
    let (ctx, mut app) = setup();
    let private = std::env::var_os("PDFNORRIS_LINE_FIXTURE");
    if let Some(path) = &private {
        app.editor = Some(Editor::from_bytes(std::fs::read(path).unwrap()).unwrap());
    }
    let editor = app.editor.as_mut().unwrap();
    let page = editor.info.pages[0].clone();
    if private.is_none() {
        for y in [80., 320.] {
            editor
                .add_drawing(
                    0,
                    Drawing::from_view(
                        &page,
                        Kind::Line,
                        [100., 200.],
                        [260., y],
                        1.,
                        [0.; 3],
                        1,
                        1,
                    ),
                )
                .unwrap();
        }
    }
    let items = editor.drawings(0).unwrap();
    let mut checked = 0;
    for item in items {
        if item.drawing.kind != Kind::Line {
            continue;
        }
        let ends = item.drawing.view_points(&page);
        if (ends[0][0] - ends[1][0]).abs() < 4. || (ends[0][1] - ends[1][1]).abs() < 4. {
            continue;
        }
        app.drawing.selected = vec![item];
        app.drawing.page = 0;
        app.zoom = 0.8;
        let origin = Pos2::new(10., 20.);
        let expected = [0, 1].map(|i| origin + Vec2::new(ends[i][0], ends[i][1]) * app.zoom);
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let rect = Rect::from_min_size(origin, Vec2::splat(900.));
            let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
            app.drawing_canvas(ui, 0, &page, rect, &response);
        });
        assert!(output.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::LineSegment{points,stroke} if *points==expected && stroke.color==icons::ACCENT)));
        assert!(!output.shapes.iter().any(
            |s| matches!(&s.shape,egui::Shape::Path(path) if path.closed && path.points.len()==4)
        ));
        output.textures_delta.clear();
        checked += 1;
    }
    assert!(checked >= 2);
    eprintln!("Verified {checked} diagonal selections");
}
#[test]
#[ignore = "Local PDFNORRIS_BLUR_PDF input; run with --ignored --nocapture"]
fn corpus_blur_probe() {
    fn probe() -> Result<&'static str> {
        let path = std::env::var_os("PDFNORRIS_BLUR_PDF").ok_or("input")?;
        let editor = Editor::from_bytes(std::fs::read(path).map_err(|_| "read")?)?;
        let (ctx, mut app) = setup();
        app.install_opened(editor);
        app.workspace = Workspace::Edit;
        app.tool = Tool::Edit;
        app.fit = Fit::Manual;
        app.zoom = 1.;
        let editor = app.editor.as_ref().unwrap();
        let original = editor.bytes.clone();
        let mut candidate = None;
        'pages: for page in 0..editor.info.pages.len().min(3) {
            for (index, block) in editor.blocks(page)?.iter().enumerate() {
                let t = &block.editor_text;
                if block.invisible || t.len() > 2048 || t.split_whitespace().count() < 3 {
                    continue;
                }
                let Some(at) = t.find(' ') else { continue };
                let Some(word) = t.split_whitespace().find(|w| {
                    (2..=6).contains(&w.chars().count()) && w.chars().all(char::is_alphabetic)
                }) else {
                    continue;
                };
                let mut draft = t.clone();
                draft.insert_str(at + 1, &format!("{word} "));
                candidate = Some((page, index, draft));
                break 'pages;
            }
        }
        let Some((page, index, draft)) = candidate else {
            return Ok("no_candidate");
        };
        let s = app
            .selection_for(page, Target::Block(index))
            .ok_or("selection")?;
        app.begin_text(&ctx, s);
        let Some(inline) = app.inline.as_mut() else {
            return Ok("unavailable");
        };
        inline.selection.draft = draft.clone();
        inline.background.texture = Some(ctx.load_texture(
            "page",
            egui::ColorImage::filled([1, 1], Color32::WHITE),
            Default::default(),
        ));
        let size = Vec2::new(inline.view.width, inline.view.height);
        for _ in 0..3 {
            ctx.run_ui(Default::default(), |ui| {
                inline.draw(ui, Rect::from_min_size(Pos2::ZERO, size), 1.);
            })
            .textures_delta
            .clear();
        }
        let flowing = inline.flowing_text(&draft);
        let displayed = inline.displayed_lines(&flowing);
        let preview = inline.preview_rows.clone();
        let preview_characters = inline.preview_characters.clone();

        if !app.finish_text() {
            return Ok("commit_error");
        }
        let e = app.editor.as_mut().unwrap();
        let saved = e.bytes.clone();
        e.undo()?;
        if e.bytes != original {
            return Ok("undo_error");
        }
        e.redo()?;
        if e.bytes != saved {
            return Ok("redo_error");
        }
        if let Some(dir) = std::env::var_os("PDFNORRIS_BLUR_OUTPUT") {
            use std::io::Write;
            std::fs::File::create_new(std::path::Path::new(&dir).join("result.pdf"))
                .and_then(|mut file| file.write_all(&saved))
                .map_err(|_| "copy")?;
        }
        let reopened = Editor::from_bytes(saved.as_ref().clone())?;
        let Some(visible) = displayed else {
            return Ok("fallback");
        };
        let lines = pdfcraft_edit::text_lines(&reopened.doc, page).map_err(|_| "extract")?;
        let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let rows = lines
            .chunk_by(|a, b| (a.baseline()[1] - b.baseline()[1]).abs() < 0.1)
            .map(|runs| runs.iter().map(|r| compact(&r.text)).collect::<String>())
            .collect::<Vec<_>>();
        let expected = visible
            .lines()
            .map(compact)
            .filter(|r| !r.is_empty())
            .collect::<Vec<_>>();
        if expected.is_empty() {
            return Ok("empty");
        }
        // A match of words alone cannot detect an entire row shifting.
        // Match complete adjacent runs before comparing their first origins.
        let view = &reopened.info.pages[page];
        if let Some(dir) = std::env::var_os("PDFNORRIS_BLUR_OUTPUT") {
            let rows: Vec<Vec<_>> = preview_characters
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|(ch, pos)| (*ch, view.view_to_user(pos.x, pos.y)))
                        .collect()
                })
                .collect();
            let evidence = serde_json::json!({"page": page, "rows": rows});
            std::fs::write(
                std::path::Path::new(&dir).join("glyphs.json"),
                evidence.to_string(),
            )
            .map_err(|_| "glyph evidence")?;
        }
        let blocks = reopened.blocks(page)?;
        let mut worst = 0_f32;
        let mut matched = 0;
        let mut anchored_rows = true;
        let mut used = std::collections::HashSet::new();
        let physical: Vec<_> = blocks
            .iter()
            .flat_map(|b| &b.rows)
            .filter_map(|row| {
                let first = *row.first()?;
                let text = row
                    .iter()
                    .map(|&id| compact(&lines[id].text))
                    .collect::<String>();
                Some((first, text))
            })
            .collect();
        for (text, point) in expected.iter().zip(&preview) {
            let at = |i: usize| {
                let [mut x, y] = lines[i].baseline();
                // PDF extraction may omit the leading space operator.
                if lines[i].text.starts_with(char::is_whitespace)
                    && view.rotation == 0
                    && let Some(ink) = lines[i].ink.first()
                {
                    x = ink[0];
                }
                let [x, y] = view.user_to_view(x as f32, y as f32);
                Pos2::new(x, y)
            };
            let mut nearest = f32::INFINITY;
            if let Some((id, _)) = physical
                .iter()
                .filter(|(id, t)| t == text && !used.contains(id))
                .min_by(|a, b| point.distance(at(a.0)).total_cmp(&point.distance(at(b.0))))
            {
                used.insert(*id);
                nearest = at(*id).distance(*point);
            }
            anchored_rows &= nearest <= 0.5;
            if !nearest.is_finite() {
                for (i, line) in lines.iter().enumerate() {
                    let d = point.distance(at(i));
                    if d >= nearest || line.text.trim().is_empty() {
                        continue;
                    }
                    let mut tail = text.as_str();
                    for run in &lines[i..] {
                        let Some(next) = tail.strip_prefix(&compact(&run.text)) else {
                            break;
                        };
                        tail = next;
                        if tail.is_empty() {
                            nearest = d;
                            break;
                        }
                    }
                }
            }
            if nearest.is_finite() {
                matched += 1;
                worst = worst.max(nearest);
            }
        }
        let status = if matched != expected.len() || preview.len() != expected.len() {
            "unmatched"
        } else if worst <= 0.01 {
            "exact"
        } else if worst <= 0.5 {
            "subpixel"
        } else {
            "shift"
        };
        println!("ORIGIN {status}");
        if rows.windows(expected.len()).any(|w| w == expected) {
            return Ok("rows_match");
        }
        // A different column can share the same baseline. Only accept
        // entire consecutive PDF runs, never a substring within a run.
        let runs: Vec<_> = lines
            .iter()
            .map(|l| (l.baseline()[1], compact(&l.text)))
            .filter(|(_, t)| !t.is_empty())
            .collect();
        if runs
            .iter()
            .enumerate()
            .any(|(i, _)| matches_run_rows(&runs[i..], &expected))
        {
            return Ok("adjacent_runs");
        }
        if blocks.iter().any(|b| {
            b.rows
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|&id| compact(&lines[id].text))
                        .collect::<String>()
                })
                .filter(|row| !row.is_empty())
                .eq(expected.iter().cloned())
        }) {
            return Ok("visual_block");
        }
        // A preserved native row can precede a rewritten sibling in the
        // content stream. Check the physical rows by position and report
        // block fragmentation separately from line content.
        if anchored_rows && preview.len() == expected.len() {
            return Ok("separate_blocks");
        }
        Ok("rows_unconfirmed")
    }
    println!("BLUR {}", probe().unwrap_or("error"));
}

fn matches_run_rows(mut runs: &[(f64, String)], expected: &[String]) -> bool {
    let mut previous: Option<f64> = None;
    for row in expected {
        let Some((base, _)) = runs.first() else {
            return false;
        };
        if previous.is_some_and(|y| (y - base).abs() < 0.1) {
            return false;
        }
        previous = Some(*base);
        let mut remaining = row.as_str();
        while !remaining.is_empty() {
            let Some(((y, text), rest)) = runs.split_first() else {
                return false;
            };
            if (y - base).abs() >= 0.1 {
                return false;
            }
            let Some(tail) = remaining.strip_prefix(text) else {
                return false;
            };
            remaining = tail;
            runs = rest;
        }
    }
    true
}

#[test]
fn same_baseline_columns_cannot_hide_a_changed_wrap() {
    let runs = [
        (10., "red".into()),
        (10., "blue".into()),
        (4., "green".into()),
        (4., "other".into()),
    ];
    assert!(matches_run_rows(&runs, &["redblue".into(), "green".into()]));
    assert!(!matches_run_rows(
        &runs,
        &["red".into(), "bluegreen".into()]
    ));
    assert!(!matches_run_rows(&runs, &["redbluegreen".into()]));
    assert!(!matches_run_rows(&runs, &["redblu".into()]));
}

#[test]
fn turned_paragraph_keeps_uneven_spacing_on_blur() {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(
        b"BT /F1 12 Tf 0 1 -1 0 100 200 Tm (Alpha beta) Tj 0 -18 Td (Delta test) Tj 0 -14 Td (Gamma test) Tj ET"
    ));
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    assert_eq!(s.draft.lines().count(), 3);
    app.begin_text(&ctx, s);
    let inline = app.inline.as_mut().unwrap();
    inline.selection.draft = inline.selection.draft.replace("Alpha", "Bravo");
    inline.background.texture = Some(ctx.load_texture(
        "turned",
        egui::ColorImage::filled([1, 1], Color32::WHITE),
        Default::default(),
    ));
    for _ in 0..3 {
        ctx.run_ui(Default::default(), |ui| {
            inline.draw(
                ui,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(595., 842.)),
                1.,
            );
        })
        .textures_delta
        .clear();
    }
    let starts = inline.preview_rows.clone();
    assert_eq!(starts.len(), 3);
    assert!(app.finish_text());
    let reopened = Editor::from_bytes(app.editor.as_ref().unwrap().bytes.as_ref().clone()).unwrap();
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(lines.len(), 3);
    for ((line, pos), x) in lines.iter().zip(starts).zip([100., 118., 132.]) {
        assert!((pos.x - x).abs() < 0.1, "preview {pos:?}");
        assert!(
            (line.baseline()[0] - x as f64).abs() < 0.1,
            "pdf {:?}",
            line.baseline()
        );
    }
}

#[test]
fn first_word_after_an_indent_starts_at_its_pdf_position() {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(
        b"BT /F1 14 Tf 50 700 Td ( Simple line with words) Tj 0 -18 Td ( Second line) Tj ET",
    ));
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    app.begin_text(&ctx, s);
    let inline = app.inline.as_mut().unwrap();
    inline.selection.draft = " First line with words\n Second line".into();
    inline.background.texture = Some(ctx.load_texture(
        "indent",
        egui::ColorImage::filled([1, 1], Color32::WHITE),
        Default::default(),
    ));
    for _ in 0..3 {
        ctx.run_ui(Default::default(), |ui| {
            inline.draw(
                ui,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(595., 842.)),
                1.,
            );
        })
        .textures_delta
        .clear();
    }
    let starts = inline.preview_rows.clone();
    assert_eq!(starts.len(), 2);
    assert!(app.finish_text());
    let reopened = Editor::from_bytes(app.editor.as_ref().unwrap().bytes.as_ref().clone()).unwrap();
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(lines.len(), 2);
    for (line, pos) in lines.iter().zip(starts) {
        let start = pos.x;
        let x = line.ink[0][0];
        assert!((x - start as f64).abs() < 0.5, "preview={start}, pdf={x}");
    }
}

#[test]
fn widening_native_text_keeps_headings_and_original_baselines() {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(
        b"BT /F1 14 Tf 50 700 Td (Heading) Tj /F2 14 Tf 0 -21 Td (A paragraph starts here.) Tj 0 -14 Td (And continues here.) Tj ET",
    ));
    app.set_workspace(&ctx, Workspace::Edit);
    app.fit = Fit::Manual;
    app.zoom = 0.6;
    let selection = app.selection_for(0, Target::Block(0)).unwrap();
    let draft = selection.draft.clone();
    assert_eq!(draft.lines().count(), 3);
    let editor = app.editor.as_ref().unwrap();
    let original = editor.bytes.clone();
    let view = selection.view_rect(&editor.info.pages[0]);
    let expected_width = view.width() + 120.;
    let baselines = |editor: &Editor| {
        pdfcraft_edit::text_lines(&editor.doc, 0)
            .unwrap()
            .iter()
            .map(pdfcraft_edit::TextLine::baseline)
            .collect::<Vec<_>>()
    };
    let before = baselines(editor);
    app.selected = Some(selection);
    input_frame(&ctx, &mut app, vec![]);
    let start = sheet_origin(&app) + view.right_bottom().to_vec2() * app.zoom;
    let end = start + Vec2::new(120. * app.zoom, 0.);
    drag_pointer(&ctx, &mut app, start, end);
    let framed = app.selected.as_ref().unwrap();
    let actual = framed.view_rect(&app.editor.as_ref().unwrap().info.pages[0]);
    assert!((actual.width() - expected_width).abs() < 0.1);
    let editor = app.editor.as_mut().unwrap();
    assert_ne!(editor.bytes, original);
    let reopened = Editor::from_bytes(editor.bytes.as_ref().clone()).unwrap();
    assert_eq!(reopened.text_formatting(0, 0).unwrap().text, draft);
    let after = baselines(&reopened);
    assert_eq!(before.len(), after.len());
    for (a, b) in before.into_iter().zip(after) {
        assert!((a[0] - b[0]).abs() < 0.1 && (a[1] - b[1]).abs() < 0.1);
    }
    editor.undo().unwrap();
    assert_eq!(editor.bytes, original);
}

#[test]
fn narrowed_text_saves_the_preview_breaks() {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(
        b"BT /F1 14 Tf 50 700 Td (The first heading) Tj 0 -18 Td (The second paragraph.) Tj ET",
    ));
    let selection = app.selection_for(0, Target::Block(0)).unwrap();
    let original_rows = selection.draft.clone();
    let editor = app.editor.as_ref().unwrap();
    let mut view = selection.view_rect(&editor.info.pages[0]);
    view.max.x -= 30.;
    let rows = "The first\nheading\nThe second\nparagraph.";
    app.transform_with_text_rows(selection, view, Some(rows));
    let bytes = app.editor.as_ref().unwrap().bytes.as_ref().clone();
    let reopened = Editor::from_bytes(bytes).unwrap();
    let saved = reopened.text_formatting(0, 0).unwrap();
    assert_eq!(saved.text, rows);
    assert_eq!(saved.resize_source.as_deref(), Some(original_rows.as_str()));
    let lines = pdfcraft_edit::text_lines(&reopened.doc, 0).unwrap();
    assert_eq!(
        lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>(),
        rows.lines().collect::<Vec<_>>()
    );

    // The automatic wraps must remain reversible after closing and reopening.
    app.install_opened(reopened);
    app.set_workspace(&ctx, Workspace::Edit);
    app.fit = Fit::Manual;
    app.zoom = 0.6;
    let selected = app.selection_for(0, Target::Block(0)).unwrap();
    let frame = selected.view_rect(&app.editor.as_ref().unwrap().info.pages[0]);
    app.selected = Some(selected);
    input_frame(&ctx, &mut app, vec![]);
    let start = sheet_origin(&app) + frame.right_bottom().to_vec2() * app.zoom;
    let end = start + Vec2::new(120. * app.zoom, 0.);
    drag_pointer(&ctx, &mut app, start, end);
    let bytes = app.editor.as_ref().unwrap().bytes.as_ref().clone();
    let reopened = Editor::from_bytes(bytes).unwrap();
    let saved = reopened.text_formatting(0, 0).unwrap();
    assert_eq!(saved.text, original_rows);
    assert_eq!(saved.resize_source.as_deref(), Some(original_rows.as_str()));
}

#[test]
fn blank_line_keeps_the_edited_frame_when_selected_again() {
    let (ctx, mut app) = setup();
    app.install_opened(native_type_fixture(
        b"BT /F1 24 Tf 60 700 Td (Exercice de geometrie) Tj ET",
    ));
    app.set_workspace(&ctx, Workspace::Edit);
    let s = app.selection_for(0, Target::Block(0)).unwrap();
    let original = s.view_rect(&app.editor.as_ref().unwrap().info.pages[0]);
    app.begin_text(&ctx, s);
    let draft = "Exercice de lalla\n\ngeometrie";
    app.inline.as_mut().unwrap().selection.draft = draft.into();
    app.fit = Fit::Manual;
    app.zoom = 1.;
    for _ in 0..200 {
        input_frame(&ctx, &mut app, vec![]);
        if app.inline.as_ref().unwrap().screen.height() > original.height() * 2. {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let preview = app.inline.as_ref().unwrap().screen.size() / app.zoom;
    assert!(
        preview.y > original.height() * 2.,
        "{preview:?} {original:?}"
    );
    assert!(app.finish_text(), "{:?}", app.message);
    for step in 0..3 {
        let s = if step == 0 {
            app.selected.clone().unwrap()
        } else {
            app.selection_for(0, Target::Block(0)).unwrap()
        };
        let e = app.editor.as_ref().unwrap();
        let size = s.view_rect(&e.info.pages[0]).size();
        assert!(
            (size - preview).length() < 1.,
            "step {step}: {size:?} expected {preview:?}"
        );
        assert_eq!(s.draft, draft);
        if step == 0 {
            assert!(app.deselect());
        } else if step == 1 {
            app.install_opened(Editor::from_bytes(e.bytes.as_ref().clone()).unwrap());
        }
    }
}

#[test]
fn scrolling_follows_visible_page_after_thumbnail_click() {
    for mode in [Workspace::Read, Workspace::Edit] {
        let (ctx, mut app) = page_test_setup(mode);
        app.fit = Fit::Manual;
        app.zoom = 2.;
        app.select_thumbnail(0, Modifiers::NONE);
        for (offset, expected) in [(0., 0), (1150., 1), (2450., 2), (0., 0)] {
            app.scroll_offset.y = offset;
            for _ in 0..3 {
                input_frame(&ctx, &mut app, vec![]);
            }
            assert_eq!(app.page, expected);
            assert_eq!(app.selected_pages(), vec![expected]);
        }
    }
}

#[test]
fn title_controls_show_a_hand_without_activating_on_hover() {
    let (ctx, mut app) = setup();
    app.set_workspace(&ctx, Workspace::Edit);
    input_frame(&ctx, &mut app, vec![]);
    for x in [16., 65., 137., 210.] {
        let out = input_frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(Pos2::new(x, 20.))],
        );
        assert_eq!(
            out.platform_output.cursor_icon,
            egui::CursorIcon::PointingHand,
            "x={x}"
        );
        assert!(app.workspace == Workspace::Edit && !app.work.help_open);
    }
}

#[test]
fn overflow_arrows_navigate_long_document_tabs() {
    let (ctx, mut app) = setup();
    ctx.enable_accesskit();
    app.documents.push(None);
    let long = "Tuiles algébriques réduire et développer CORRIGÉ.pdf";
    app.editor.as_mut().unwrap().path = Some(PathBuf::from(long));
    let frame = |app: &mut App| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(920., 640.))),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        out.textures_delta.clear();
        out
    };
    let first = frame(&mut app);
    let nodes = &first
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes;
    assert!(
        !nodes
            .iter()
            .any(|(_, n)| n.label() == Some("Document suivant"))
    );
    let rect = nodes
        .iter()
        .find(|(_, n)| n.label() == Some(long))
        .unwrap()
        .1
        .bounds()
        .unwrap();
    assert!(rect.x1 - rect.x0 <= 125.);
    for n in 1..7 {
        let d = pdfcraft_create::blank(420., 595., 1).unwrap();
        let mut e =
            Editor::from_bytes(pdfcraft_cos::write_full(&d, &Default::default()).unwrap()).unwrap();
        e.path = Some(PathBuf::from(format!("{n} {long}")));
        app.insert_document(e);
    }
    app.activate_document(0);
    frame(&mut app);
    click_named_control(&ctx, &mut app, "Document suivant");
    assert_eq!(app.active_document, 1);
    click_named_control(&ctx, &mut app, "Document précédent");
    assert_eq!(app.active_document, 0);
}

#[test]
fn image_layer_order_survives_history_and_reopening() {
    use pdfcraft_edit::images::layers::Order::*;
    let (_, mut app) = setup();
    let e = app.editor.as_mut().unwrap();
    for x in [100., 110., 120.] {
        let png =
            pdfnorris::ocr::encode_png(&[x as u8, 40, 30, 255].repeat(20 * 20), 20, 20).unwrap();
        e.image_bytes(0, [x, 475., x + 100., 525.], "test.png", &png, None)
            .unwrap();
    }
    let order = |e: &Editor| {
        pdfcraft_edit::page_images(&e.doc, 0)
            .unwrap()
            .iter()
            .map(|im| im.rect[0] as i32)
            .collect::<Vec<_>>()
    };
    app.selected = app.selection_for(0, Target::Added(2));
    for (action, want) in [
        (Backward, [100, 120, 110]),
        (Forward, [100, 110, 120]),
        (Back, [120, 100, 110]),
        (Front, [100, 110, 120]),
    ] {
        let s = app.selected.clone().unwrap();
        app.order_image(&s, action);
        assert_eq!(
            order(app.editor.as_ref().unwrap()),
            want,
            "{:?}",
            app.message
        );
        assert_eq!(app.selected.as_ref().unwrap().rect[0], 120.);
        let e = app.editor.as_ref().unwrap();
        let mut renderer = pdfcraft_render::PageRenderer::new(e.bytes.clone(), Default::default());
        let raster = renderer.render(pdfcraft_render::RenderRequest {
            page: 0,
            scale: 1.,
            ..Default::default()
        });
        assert_eq!(raster.error, None);
        assert_eq!(raster.rgba[4 * (342 * 595 + 150)], want[2] as u8);
    }
    let e = app.editor.as_mut().unwrap();
    e.undo().unwrap();
    assert_eq!(order(e), [120, 100, 110]);
    e.redo().unwrap();
    let reopened = Editor::from_bytes(e.bytes.to_vec()).unwrap();
    assert_eq!(order(&reopened), [100, 110, 120]);
}

#[test]
fn native_image_layers_in_one_stream_keep_the_selected_image() {
    use pdfcraft_cos::{Dict, Object, Stream};
    use pdfcraft_edit::images::layers::Order;
    let (_, mut app) = setup();
    let e = app.editor.as_mut().unwrap();
    for x in [80., 90.] {
        let png = pdfnorris::ocr::encode_png(&[x as u8, 30, 40, 255].repeat(16), 4, 4).unwrap();
        e.image_bytes(0, [x, 475., x + 100., 525.], "test.png", &png, None)
            .unwrap();
    }
    e.change(false, |doc| {
        let page = pdfcraft_model::pages(doc)[0].obj;
        let mut bytes = b"/Artifact BMC 0 g 10 10 1 50 re f* EMC ".to_vec();
        for (mcid, a) in pdfcraft_edit::list_added(doc).into_iter().enumerate() {
            let obj = doc.get(a.obj);
            let Object::Stream(stream) = &*obj else {
                panic!()
            };
            bytes.extend(format!("/P <</MCID {mcid}>> BDC ").bytes());
            bytes.extend(stream.decoded().unwrap());
            bytes.extend(b" EMC ");
            bytes.push(b'\n');
        }
        let stream = doc.add(Object::Stream(Stream::flate(Dict::new(), &bytes)));
        doc.update_dict(page, |d| d.set(b"Contents".to_vec(), Object::Ref(stream)))
            .unwrap();
        Ok(())
    })
    .unwrap();
    let first = app.selection_for(0, Target::Image(0)).unwrap();
    app.order_image(&first, Order::Front);
    let next = app.selected.clone().expect("native image selection");
    assert_eq!(next.target, Target::Image(1));
    assert_eq!(next.rect, first.rect);
    let rev = app.editor.as_ref().unwrap().revision();
    app.order_image(&next, Order::Front);
    assert_eq!(app.editor.as_ref().unwrap().revision(), rev);
    app.order_image(&next, Order::Back);
    assert_eq!(app.selected.unwrap().target, Target::Image(0));
}

use super::*;

enum TabAction {
    Open,
    Close,
}

fn tab_button(ui: &mut egui::Ui, action: TabAction, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    let center = rect.center();
    let hot = response.hovered() || response.has_focus();
    let accent = Color32::from_rgb(255, 163, 83);
    if hot {
        ui.painter()
            .circle_filled(center, 11., Color32::from_white_alpha(26));
    }
    if response.has_focus() {
        ui.painter()
            .circle_stroke(center, 11., Stroke::new(1., accent));
    }
    let (axis, color) = match action {
        TabAction::Open => (Vec2::new(6., 0.), accent),
        TabAction::Close => (
            Vec2::splat(4.),
            if hot {
                accent
            } else {
                Color32::from_rgb(211, 221, 235)
            },
        ),
    };
    for delta in [axis, Vec2::new(-axis.y, axis.x)] {
        ui.painter()
            .line_segment([center - delta, center + delta], Stroke::new(1.55, color));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn document_arrow(ui: &mut egui::Ui, locale: i18n::Locale, right: bool, enabled: bool) -> bool {
    use i18n::Locale::*;
    let labels = match locale {
        French => ["Document précédent", "Document suivant"],
        English => ["Previous document", "Next document"],
        Spanish => ["Documento anterior", "Documento siguiente"],
        Italian => ["Documento precedente", "Documento successivo"],
        German => ["Vorheriges Dokument", "Nächstes Dokument"],
    };
    let label = labels[right as usize];
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(24., 30.),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let center = rect.center();
    if enabled && (response.hovered() || response.has_focus()) {
        ui.painter()
            .circle_filled(center, 11., Color32::from_white_alpha(36));
    }
    let dx = if right { 2.5 } else { -2.5 };
    let color = if enabled {
        Color32::from_rgb(255, 154, 58)
    } else {
        Color32::from_gray(110)
    };
    for dy in [-5., 5.] {
        ui.painter().line_segment(
            [center + Vec2::new(-dx, dy), center + Vec2::new(dx, 0.)],
            Stroke::new(2., color),
        );
    }
    enabled
        && response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(label)
            .clicked()
}

impl App {
    fn title_drag(&self, ctx: &egui::Context, response: egui::Response) {
        if response.double_clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(
                !ctx.input(|i| i.viewport().maximized.unwrap_or(false)),
            ));
        } else if response.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
    }
    pub(super) fn move_document_tab(&mut self, from: usize, to: usize) {
        if from >= self.documents.len() || to >= self.documents.len() || from == to {
            return;
        }
        let state = self.documents.remove(from);
        self.documents.insert(to, state);
        self.active_document = if self.active_document == from {
            to
        } else if from < self.active_document && self.active_document <= to {
            self.active_document - 1
        } else if to <= self.active_document && self.active_document < from {
            self.active_document + 1
        } else {
            self.active_document
        };
    }
    pub(super) fn tabs(&mut self, root: &mut egui::Ui) {
        let locale = self.locale;
        let ctx = root.ctx().clone();
        self.page_drop_document = None;
        if self.tab_drag.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.tab_drag = None;
        }
        egui::Panel::top("workspace-tabs")
            .exact_size(40.)
            .frame(egui::Frame::new().fill(icons::RAIL).inner_margin(4.))
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    let (logo, response) =
                        ui.allocate_exact_size(Vec2::new(25., 28.), egui::Sense::click_and_drag());
                    icons::draw(ui.painter(), Icon::Brand, logo.shrink(1.), Color32::WHITE);
                    if response.has_focus() {
                        ui.painter().rect_stroke(
                            logo,
                            4.,
                            Stroke::new(2., icons::ACCENT),
                            StrokeKind::Inside,
                        );
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            ui.is_enabled(),
                            locale.text("Aide et réglages · F1"),
                        )
                    });
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(locale.text("Aide et réglages · F1"))
                        .clicked()
                    {
                        self.work.help_open = true;
                    }
                    for (tab, label) in [
                        (Workspace::Read, locale.text("Lecture")),
                        (Workspace::Edit, locale.text("Modifier")),
                        (Workspace::Pages, locale.text("Pages")),
                    ] {
                        let backdrop = ui.painter().add(egui::Shape::Noop);
                        let response = ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(label).color(Color32::WHITE).size(12.),
                                )
                                .selected(self.workspace == tab)
                                .fill(if self.workspace == tab {
                                    Color32::from_rgb(190, 76, 5)
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(6.)
                                .min_size(Vec2::new(65., 29.)),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if self.workspace != tab && response.hovered() {
                            let shadow = egui::epaint::Shadow {
                                offset: [0, 2],
                                blur: 5,
                                spread: 0,
                                color: Color32::from_black_alpha(100),
                            };
                            ui.painter().set(
                                backdrop,
                                egui::Shape::Vec(vec![
                                    shadow.as_shape(response.rect, 6.).into(),
                                    egui::Shape::rect_filled(
                                        response.rect,
                                        6.,
                                        Color32::from_rgb(35, 49, 71),
                                    ),
                                ]),
                            );
                        }
                        if response.clicked() {
                            self.set_workspace(&ctx, tab);
                        }
                    }
                    ui.add_space(8.);
                    let mut activate = None;
                    let mut close = None;
                    let mut cards = Vec::new();
                    let available = (ui.available_width() - 178.).max(32.);
                    let gap = ui.spacing().item_spacing.x;
                    let count = self.documents.len();
                    let overflow = count > 1
                        && count as f32 * (124. + 6. + 30. + 6. + 3. * gap) - gap > available;
                    let available = if overflow {
                        if document_arrow(ui, locale, false, self.active_document > 0) {
                            activate = self.active_document.checked_sub(1);
                        }
                        (available - 2. * (24. + gap)).max(32.)
                    } else {
                        available
                    };
                    let key = ui.id().with("last-active-tab");
                    let reveal = ctx.data_mut(|d| {
                        let value = (self.active_document, count, overflow);
                        let changed = d.get_temp::<(usize, usize, bool)>(key) != Some(value);
                        d.insert_temp(key, value);
                        changed
                    });
                    let strip = egui::ScrollArea::horizontal()
                        .id_salt("document-tabs")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .max_width(available)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for index in 0..self.documents.len() {
                                    let label = self.document_label(index);
                                    let dirty = self.document_dirty(index);
                                    let close_label = locale.close_document(&label);
                                    let frame = egui::Frame::new()
                                        .fill(if index == self.active_document {
                                            Color32::from_rgb(42, 61, 89)
                                        } else {
                                            Color32::from_rgb(25, 37, 57)
                                        })
                                        .corner_radius(6.)
                                        .inner_margin(3.)
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let r = ui
                                                    .add_sized(
                                                        Vec2::new(124., 25.),
                                                        egui::Button::new(
                                                            egui::RichText::new(&label)
                                                                .color(Color32::WHITE)
                                                                .size(11.),
                                                        )
                                                        .selected(index == self.active_document)
                                                        .frame(false)
                                                        .truncate()
                                                        .sense(egui::Sense::click_and_drag())
                                                        .min_size(Vec2::new(124., 25.)),
                                                    )
                                                    .on_hover_text(&label);
                                                if r.drag_started() {
                                                    self.tab_drag = Some(index);
                                                }
                                                if r.clicked() {
                                                    activate = Some(index);
                                                }
                                                let (dot, _) = ui.allocate_exact_size(
                                                    Vec2::new(6., 25.),
                                                    egui::Sense::hover(),
                                                );
                                                if dirty {
                                                    ui.painter().circle_filled(
                                                        dot.center(),
                                                        2.5,
                                                        Color32::from_rgb(245, 65, 80),
                                                    );
                                                }
                                                if tab_button(ui, TabAction::Close, &close_label)
                                                    .on_hover_text(close_label)
                                                    .clicked()
                                                {
                                                    close = Some(index);
                                                }
                                            });
                                        });
                                    if overflow && reveal && index == self.active_document {
                                        ui.scroll_to_rect(frame.response.rect, None);
                                    }
                                    cards.push((index, frame.response.rect));
                                }
                            });
                            if self.tab_drag.is_some() || self.page_drag.is_some() {
                                if let Some(pos) = ui.ctx().pointer_hover_pos() {
                                    let bounds = ui.clip_rect();
                                    let delta = if pos.y < bounds.top() || pos.y > bounds.bottom() {
                                        0.
                                    } else if pos.x < bounds.left() + 26. {
                                        1.
                                    } else if pos.x > bounds.right() - 26. {
                                        -1.
                                    } else {
                                        0.
                                    };
                                    ui.scroll_with_delta(Vec2::new(
                                        delta * ui.input(|i| i.stable_dt.min(0.05)) * 420.,
                                        0.,
                                    ));
                                }
                            }
                        });
                    if overflow
                        && document_arrow(ui, locale, true, self.active_document + 1 < count)
                    {
                        activate = Some(self.active_document + 1);
                    }
                    let add = tab_button(ui, TabAction::Open, locale.text("Ouvrir un autre PDF"));
                    if add
                        .on_hover_text(locale.text("Ouvrir un autre PDF · Ctrl+O"))
                        .clicked()
                    {
                        self.pick_open();
                    }
                    if self.page_drag.is_some() {
                        let now = ctx.input(|i| i.time);
                        let target = ctx
                            .pointer_interact_pos()
                            .and_then(|pos| {
                                cards.iter().find(|(_, rect)| {
                                    strip.inner_rect.contains(pos) && rect.contains(pos)
                                })
                            })
                            .map(|&(index, rect)| (index, rect));
                        if target.is_none_or(|(index, _)| index == self.active_document) {
                            self.page_tab_hover = None;
                        }
                        if let Some((index, rect)) = target {
                            if index != self.active_document || self.foreign_page_drag() {
                                self.page_drop_document = Some(index);
                                ctx.set_cursor_icon(egui::CursorIcon::Copy);
                                ui.painter().with_clip_rect(strip.inner_rect).rect_stroke(
                                    rect.shrink(1.),
                                    6.,
                                    Stroke::new(2., icons::ACCENT),
                                    StrokeKind::Inside,
                                );
                                if ctx.input(|i| {
                                    i.pointer.button_released(egui::PointerButton::Primary)
                                }) {
                                    if self.page_transfer.is_some() {
                                        self.hover_page_tab(index);
                                        if self.foreign_page_drag() {
                                            let at = self
                                                .editor
                                                .as_ref()
                                                .map_or(0, |e| e.info.pages.len());
                                            self.drop_transferred_pages(at);
                                        } else {
                                            self.cancel_page_drag();
                                        }
                                    } else {
                                        self.page_drag = None;
                                        self.copy_pages_to_document(index);
                                    }
                                    self.page_drop_document = None;
                                    activate = None;
                                    close = None;
                                } else if index != self.active_document {
                                    let since = match self.page_tab_hover {
                                        Some((previous, since)) if previous == index => since,
                                        _ => {
                                            self.page_tab_hover = Some((index, now));
                                            now
                                        }
                                    };
                                    if now - since >= 0.45 {
                                        self.hover_page_tab(index);
                                        self.page_tab_hover = None;
                                    } else {
                                        ctx.request_repaint_after(
                                            std::time::Duration::from_millis(50),
                                        );
                                    }
                                }
                            }
                        } else {
                            self.page_tab_hover = None;
                        }
                    }
                    if let Some(source) = self.tab_drag {
                        if let Some(pos) = ctx.pointer_hover_pos() {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                            let target = pages::PageDropTarget::closest(source, pos, &cards, false);
                            if let Some(target) = target {
                                ui.painter().with_clip_rect(strip.inner_rect).line_segment(
                                    target.marker,
                                    Stroke::new(3., Color32::from_rgb(116, 207, 255)),
                                );
                                egui::Area::new(egui::Id::new("dragged-document-tab"))
                                    .order(egui::Order::Tooltip)
                                    .interactable(false)
                                    .fixed_pos(pos + Vec2::new(8., 14.))
                                    .show(&ctx, |ui| {
                                        egui::Frame::new()
                                            .fill(Color32::from_rgb(35, 62, 99))
                                            .corner_radius(7.)
                                            .inner_margin(9.)
                                            .show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new(
                                                        self.document_label(source),
                                                    )
                                                    .color(Color32::WHITE),
                                                );
                                            });
                                    });
                                if ctx.input(|i| {
                                    i.pointer.button_released(egui::PointerButton::Primary)
                                }) {
                                    if strip.inner_rect.expand(8.).contains(pos) {
                                        self.move_document_tab(source, target.destination);
                                    }
                                    self.tab_drag = None;
                                    activate = None;
                                    close = None;
                                }
                            }
                        }
                        if !ctx.input(|i| i.pointer.primary_down()) {
                            self.tab_drag = None;
                        }
                    }
                    if let Some(index) = activate {
                        self.activate_document(index);
                    }
                    if let Some(index) = close {
                        self.close_document(index);
                    }
                    let free = ui.available_width() - 134.;
                    if free > 1. {
                        let (_, response) = ui.allocate_exact_size(
                            Vec2::new(free, 28.),
                            egui::Sense::CLICK | egui::Sense::DRAG,
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Other,
                                true,
                                locale.text("Barre de titre"),
                            )
                        });
                        self.title_drag(&ctx, response);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (icon, label) in [
                            (Icon::Close, locale.text("Fermer la fenêtre")),
                            (Icon::Maximize, locale.text("Agrandir la fenêtre")),
                            (Icon::Minimize, locale.text("Réduire la fenêtre")),
                        ] {
                            if icons::title_key(ui, icon, label)
                                .on_hover_text(label)
                                .clicked()
                            {
                                ctx.send_viewport_cmd(match icon {
                                    Icon::Close => egui::ViewportCommand::Close,
                                    Icon::Minimize => egui::ViewportCommand::Minimized(true),
                                    _ => egui::ViewportCommand::Maximized(
                                        !ctx.input(|i| i.viewport().maximized.unwrap_or(false)),
                                    ),
                                });
                            }
                        }
                        self.language_button(ui);
                    });
                });
            });
    }
}

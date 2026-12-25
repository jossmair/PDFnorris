use super::*;

pub(super) fn page_texture_scale(requested: f32, longest_side: f32, limit: usize) -> f32 {
    // Leave one pixel for rounding in the PDF rasterizer.
    let cap = limit.saturating_sub(1).max(1) as f32 / longest_side.max(1.);
    requested.clamp(0.25, 4.).min(cap)
}

impl App {
    pub(super) fn zoom_document(&mut self, zoom: f32) {
        self.scroll_offset = (self.scroll_offset - self.pan_margin).max(Vec2::ZERO);
        self.pan_margin = Vec2::ZERO;
        let old = self.zoom;
        let new = zoom.clamp(0.2, 4.);
        if let Some(editor) = &self.editor
            && self.canvas.is_positive()
        {
            let pages: Vec<_> = editor
                .info
                .pages
                .iter()
                .map(|p| Vec2::new(p.width, p.height))
                .collect();
            self.scroll_offset = zoom_offset(
                self.scroll_offset,
                self.canvas.size() / 2.,
                self.canvas.size(),
                old,
                new,
                &pages,
            );
        }
        self.zoom = new;
        self.fit = Fit::Manual;
        if let Some(inline) = self.inline.as_mut().filter(|inline| !inline.committed) {
            inline.focus = true;
        }
    }
    pub(super) fn document_canvas(&mut self, root: &mut egui::Ui) {
        let locale = self.locale;
        let ctx = root.ctx().clone();
        let mut visible = Vec::new();
        let mut surfaces = Vec::new();
        let mut hovered_text = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(227, 234, 244))
                    .inner_margin(if self.editor.is_some() { 12. } else { 0. }),
            )
            .show(root, |ui| {
                let had_viewport = self.canvas.is_positive();
                self.canvas = ui.max_rect();
                let Some(e) = &self.editor else {
                    let welcome = ui.max_rect();
                    let compact = welcome.height() < 370.;
                    if !compact && welcome.width() > 560. {
                        egui::Image::from_bytes("bytes://welcome-impact.png", include_bytes!("../../assets/welcome-impact.png").as_slice()).maintain_aspect_ratio(false).paint_at(ui,welcome);
                    }
                    let logo_height = (welcome.height() * 0.41).min(welcome.width()*0.48).min(320.);
                    let logo_size = Vec2::new(logo_height * 4. / 3., logo_height);
                    let signature = Rect::from_min_size(
                        Pos2::new(welcome.center().x - logo_size.x / 2., welcome.top() + 12.),
                        logo_size,
                    );
                    let mut header = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(signature)
                            .layout(egui::Layout::top_down(egui::Align::Center)),
                    );
                    let slogan = locale.text(pdfnorris::SLOGAN);
                    let artwork_height = logo_height * 0.84;
                    header.add(
                        egui::Image::from_bytes(
                            "bytes://pdfnorris-welcome.png",
                            include_bytes!("../../assets/pdfnorris-welcome.png").as_slice(),
                        )
                        .uv(Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 0.84)))
                        .fit_to_exact_size(Vec2::new(logo_size.x, artwork_height))
                        .maintain_aspect_ratio(false)
                        .alt_text(format!("{} — {slogan}", pdfnorris::APP_NAME)),
                    );
                    header.label(
                        egui::RichText::new(format!("« {slogan} »"))
                            .strong()
                            .size((logo_height * 0.073).clamp(10., 17.))
                            .color(Color32::from_rgb(25, 30, 37)),
                    );
                    ui.vertical_centered(|ui| {
                        ui.add_space((welcome.height()*0.5-12.).max(logo_height + 24.));
                        if !compact {
                            ui.heading(egui::RichText::new(locale.text("Ouvrir un document PDF")).size(23.).strong().color(icons::INK));
                            ui.add_space(6.);
                            ui.label(egui::RichText::new(locale.text("Glissez votre PDF dans cette fenêtre ou choisissez un fichier.")).size(15.).color(icons::INK));
                            ui.add_space(18.);
                        }
                        ui.spacing_mut().button_padding = Vec2::new(20., 10.);
                        ui.spacing_mut().icon_spacing = 12.;
                        let folder = egui::Image::from_bytes(
                            "bytes://welcome-folder.png",
                            include_bytes!("../../assets/welcome-folder.png").as_slice(),
                        ).fit_to_exact_size(Vec2::new(42., 28.));
                        let open = egui::Button::image_and_text(
                            folder,
                            egui::RichText::new(locale.text("Choisir un fichier…"))
                                .size(16.).strong().color(Color32::WHITE),
                        )
                        .min_size(Vec2::new(0., 48.))
                        .fill(icons::RAIL)
                        .stroke(egui::Stroke::new(1., Color32::from_rgb(50, 65, 87)))
                        .corner_radius(14.);
                        let response = ui.add(open);
                        if response.hovered() || response.has_focus() {
                            ui.painter().rect_stroke(response.rect.expand(2.),14.,egui::Stroke::new(2.,icons::ACCENT),egui::StrokeKind::Outside);
                        }
                        if response.clicked() {
                            self.pick_open();
                        }
                    });
                    return;
                };
                let pages = e.info.pages.clone();
                let width = ui.available_width();
                if !matches!(self.fit, Fit::Manual) && self.pan_margin != Vec2::ZERO {
                    self.scroll_offset = (self.scroll_offset - self.pan_margin).max(Vec2::ZERO);
                    self.pan_margin = Vec2::ZERO;
                }
                let old_zoom = self.zoom;
                if let Some(p) = pages.get(self.page) {
                    match self.fit {
                        Fit::Width => self.zoom = ((width - 28.) / p.width).clamp(0.2, 4.),
                        Fit::Page => {
                            self.zoom = ((width - 28.) / p.width)
                                .min((ui.available_height() - 24.) / p.height)
                                .clamp(0.2, 4.)
                        }
                        Fit::Manual => {}
                    }
                }
                if !matches!(self.fit, Fit::Manual) {
                    if had_viewport && self.jump.is_none() && (self.zoom - old_zoom).abs() > 0.0001
                    {
                        let sizes: Vec<_> =
                            pages.iter().map(|p| Vec2::new(p.width, p.height)).collect();
                        self.scroll_offset.y = zoom_offset(
                            self.scroll_offset,
                            Vec2::new(width / 2., ui.available_height() / 2.),
                            ui.available_size(),
                            old_zoom,
                            self.zoom,
                            &sizes,
                        )
                        .y;
                    }
                    self.scroll_offset.x = 0.;
                }
                // Read pinch / Ctrl+wheel before laying out the scroll area. Zoom the
                // document, not the interface, and keep the PDF point under the pointer.
                if ui.rect_contains_pointer(ui.max_rect()) {
                    let delta = ctx.input(|i| i.zoom_delta());
                    if delta.is_finite() && delta > 0. && (delta - 1.).abs() > 0.0001 {
                        let old = self.zoom;
                        self.zoom = (old * delta).clamp(0.2, 4.);
                        self.fit = Fit::Manual;
                        let pointer = ctx.pointer_hover_pos().unwrap_or(ui.max_rect().center())
                            - ui.max_rect().min;
                        let sizes: Vec<_> =
                            pages.iter().map(|p| Vec2::new(p.width, p.height)).collect();
                        self.scroll_offset = zoom_offset(
                            self.scroll_offset,
                            pointer,
                            ui.available_size(),
                            old,
                            self.zoom,
                            &sizes,
                        );
                        ctx.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
                    }
                }
                let (egui_down, pointer) = ctx.input(|i| {
                    (
                        i.pointer.button_down(egui::PointerButton::Middle),
                        i.pointer.hover_pos().or(i.pointer.interact_pos()),
                    )
                });
                let middle_down = self.middle_input.down || egui_down;
                let pos = if self.middle_input.down {
                    self.middle_input.position
                } else {
                    pointer
                };
                let middle_delta = if self.middle_input.down {
                    std::mem::take(&mut self.middle_input.delta)
                } else {
                    ctx.input(|i| i.pointer.delta())
                };
                if !middle_down {
                    self.middle_panning = false;
                }
                if middle_down
                    && !self.middle_panning
                    && !self.printing.open
                    && !self.work.discard_dialog
                    && self.recognition.is_none()
                    && pos.is_some_and(|p| ui.max_rect().contains(p))
                {
                    self.middle_panning = true;
                    self.fit = Fit::Manual;
                    if self.pan_margin == Vec2::ZERO {
                        self.pan_margin = ui.available_size();
                        self.scroll_offset += self.pan_margin;
                    }
                }
                let middle_pan = self.middle_panning && middle_down;
                let single_page_padding = if pages.len() == 1 {
                    ((ui.available_height() - pages[0].height * self.zoom) / 2.).max(0.)
                } else {
                    0.
                };
                if middle_pan {
                    self.scroll_offset = (self.scroll_offset - middle_delta).max(Vec2::ZERO);
                }
                let viewport_height = ui.available_height();
                let document_height: f32 = pages
                    .iter()
                    .map(|p| p.height * self.zoom + if pages.len() > 1 { 20. } else { 0. })
                    .sum();
                let jumping = self.jump.is_some();
                let scroll = egui::ScrollArea::both()
                    .id_salt("document-scroll")
                    .scroll_source(if self.tool == Tool::Hand && !middle_pan {
                        egui::scroll_area::ScrollSource::ALL
                    } else {
                        egui::scroll_area::ScrollSource::default()
                    })
                    .on_hover_cursor(egui::CursorIcon::Default)
                    .on_drag_cursor(egui::CursorIcon::Default)
                    .scroll_offset(self.scroll_offset)
                    .auto_shrink([false, false])
                    .show_viewport(ui, |ui, viewport| {
                        // Match the fixed 20pt page gap used by pointer-anchored zoom.
                        ui.spacing_mut().item_spacing.y = 0.;
                        ui.set_min_size(Vec2::new(
                            width - 1. + 2. * self.pan_margin.x,
                            (document_height + 2. * single_page_padding).max(viewport_height)
                                + 2. * self.pan_margin.y,
                        ));
                        ui.add_space(single_page_padding + self.pan_margin.y);
                        for (page, p) in pages.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add_space(
                                    self.pan_margin.x
                                        + ((width - 18. - p.width * self.zoom) / 2.).max(0.),
                                );
                                if self.page_ui(ui, page, p, &mut surfaces) {
                                    visible.push(page);
                                    if let Some(pos) = ctx.pointer_hover_pos().filter(|pos| {
                                        surfaces.last().is_some_and(|r| r.contains(*pos))
                                    }) {
                                        let q = (pos - surfaces.last().unwrap().min) / self.zoom;
                                        hovered_text |= self.text.get(&page).is_some_and(|t| {
                                            t.glyphs.iter().any(|g| {
                                                !g.text.trim().is_empty()
                                                    && q.x >= g.rect[0]
                                                    && q.x <= g.rect[2]
                                                    && q.y >= g.rect[1]
                                                    && q.y <= g.rect[3]
                                            })
                                        });
                                    }
                                }
                            });
                            if pages.len() > 1 {
                                ui.add_space(20.);
                            }
                        }
                        viewport.top()
                    });
                self.scroll_offset = scroll.state.offset;
                // Track the viewport, independent of page height and zoom.
                let key = scroll.id.with(("visible-page-offset", self.active_document));
                let previous = ctx.data_mut(|d| {
                    let old = d.get_temp::<f32>(key);
                    d.insert_temp(key, scroll.inner);
                    old
                });
                if !jumping && previous.is_some_and(|y| y != scroll.inner)
                    && !visible.is_empty()
                {
                    let center = scroll.inner_rect.center().y;
                    let best = surfaces.iter().enumerate().min_by(|(_, a), (_, b)| {
                        let distance = |r: &Rect| (center - center.clamp(r.top(), r.bottom())).abs();
                        distance(a).total_cmp(&distance(b))
                    }).map_or(0, |(index, _)| index);
                    let page = if scroll.inner <= 0.5 {
                        0
                    } else if scroll.inner + scroll.inner_rect.height() >= scroll.content_size.y - 0.5 {
                        pages.len()-1
                    } else {
                        visible[best]
                    };
                    if page != self.page {
                        self.follow_visible_page(page);
                        ctx.request_repaint();
                    }
                }
                if self.workspace == Workspace::Read
                    && self.tool == Tool::Select
                    && !self.printing.open
                    && ctx.pointer_hover_pos().is_some_and(|p| {
                        scroll.inner_rect.contains(p) && ctx.layer_id_at(p) == Some(ui.layer_id())
                    })
                {
                    ctx.set_cursor_icon(if hovered_text {
                        egui::CursorIcon::Text
                    } else {
                        egui::CursorIcon::Default
                    });
                }
                if self.tool == Tool::Highlight && !self.printing.open && self.recognition.is_none()
                {
                    if let Some(pos) = ctx
                        .pointer_hover_pos()
                        .filter(|p| scroll.inner_rect.contains(*p))
                    {
                        ctx.set_cursor_icon(if surfaces.iter().any(|r| r.contains(pos)) {
                            egui::CursorIcon::Text
                        } else {
                            egui::CursorIcon::Default
                        });
                    }
                }
                if self.tool == Tool::Text
                    && self.inline.is_none()
                    && self.selected.is_none()
                    && !self.printing.open
                    && self.recognition.is_none()
                {
                    if let Some(pos) = ctx.pointer_hover_pos().filter(|pos| {
                        scroll.inner_rect.contains(*pos)
                            && ctx.layer_id_at(*pos) == Some(ui.layer_id())
                    }) {
                        ctx.set_cursor_icon(if surfaces.iter().any(|r| r.contains(pos)) {
                            egui::CursorIcon::Crosshair
                        } else {
                            egui::CursorIcon::Default
                        });
                    }
                }
                if self.tool == Tool::Hand
                    && !self.printing.open
                    && self.recognition.is_none()
                    && self.image_crop.is_none()
                    && ctx.pointer_hover_pos().is_some_and(|p| {
                        scroll.inner_rect.contains(p) && ctx.layer_id_at(p) == Some(ui.layer_id())
                    })
                {
                    let on_page = ctx
                        .pointer_hover_pos()
                        .is_some_and(|p| surfaces.iter().any(|r| r.contains(p)));
                    ctx.set_cursor_icon(if !on_page {
                        egui::CursorIcon::Default
                    } else if ctx.input(|i| i.pointer.primary_down()) {
                        egui::CursorIcon::Grabbing
                    } else {
                        egui::CursorIcon::Grab
                    });
                }
                let moving_object = self
                    .drag
                    .as_ref()
                    .is_some_and(|d| matches!(d.mode, DragMode::Move))
                    || self.marquee.is_moving()
                    || self.drawing.is_moving();
                if moving_object
                    && ctx.input(|i| i.pointer.primary_down())
                    && !self.printing.open
                    && self.recognition.is_none()
                    && self.image_crop.is_none()
                    && ctx.pointer_hover_pos().is_some_and(|p| {
                        scroll.inner_rect.contains(p) && ctx.layer_id_at(p) == Some(ui.layer_id())
                    })
                {
                    ctx.set_cursor_icon(egui::CursorIcon::Move);
                }
                if middle_pan {
                    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                }
                let gray_click = ctx
                    .input(|i| {
                        i.pointer
                            .button_pressed(egui::PointerButton::Primary)
                            .then(|| i.pointer.interact_pos())
                            .flatten()
                    })
                    .is_some_and(|pos| {
                        scroll.inner_rect.contains(pos)
                            && !surfaces.iter().any(|r: &Rect| r.contains(pos))
                    });
                if gray_click {
                    self.deselect();
                }
            });
        let longest_side = visible
            .iter()
            .filter_map(|&page| self.editor.as_ref()?.info.pages.get(page))
            .map(|p| p.width.max(p.height))
            .fold(0.0, f32::max);
        let scale = page_texture_scale(
            self.zoom * ctx.pixels_per_point(),
            longest_side,
            ctx.input(|i| i.max_texture_side),
        );
        self.raster
            .queue(&visible, &self.thumbnail_visible, scale, &ctx);
    }
    fn inventory(&mut self, page: usize) {
        let Some(e) = &self.editor else { return };
        if let std::collections::hash_map::Entry::Vacant(entry) = self.objects.entry(page) {
            match pdfnorris::document::guarded(|| {
                pdfcraft_edit::editable_objects(&e.doc, page).map_err(|e| e.to_string())
            }) {
                Ok(mut list) => {
                    if let Ok(blocks) = e.blocks(page) {
                        for object in &mut list {
                            if object.target.kind == ObjectKind::Text {
                                if let Some(block) = blocks.get(object.target.index) {
                                    object.rect = block.rect;
                                }
                            }
                        }
                    }
                    entry.insert(list);
                }
                Err(e) => self.message = Some(format!("Sélection limitée sur cette page : {e}")),
            }
        }
        if let std::collections::hash_map::Entry::Vacant(entry) = self.text.entry(page) {
            if let Ok(t) = e.text(page) {
                entry.insert(t);
            }
        }
    }
    pub(super) fn hit(&self, page: usize, p: &PageInfo, point: Pos2) -> Option<Selection> {
        let user = p.view_to_user(point.x, point.y);
        if matches!(self.tool, Tool::Highlight | Tool::Comment | Tool::Select) {
            if let Some(e) = &self.editor {
                if let Some(a) = e.info.annotations.iter().rev().find(|a| {
                    a.page == page
                        && user[0] >= a.rect[0]
                        && user[0] <= a.rect[2]
                        && user[1] >= a.rect[1]
                        && user[1] <= a.rect[3]
                }) {
                    if a.subtype == "Text" {
                        return self.selection_for(page, Target::Comment(a.index));
                    }
                    if self.tool == Tool::Highlight {
                        return self.selection_for(page, Target::Highlight(a.index));
                    }
                }
            }
        }
        let objects = self.objects.get(&page)?;
        let object = objects
            .iter()
            .filter(|o| {
                user[0] as f64 >= o.rect[0]
                    && user[0] as f64 <= o.rect[2]
                    && user[1] as f64 >= o.rect[1]
                    && user[1] as f64 <= o.rect[3]
            })
            .min_by_key(|o| match o.target.kind {
                ObjectKind::Text => 0,
                ObjectKind::Added if o.content_type == "text" => 0,
                ObjectKind::Added => 1,
                ObjectKind::Image => 2,
            })?;
        self.selection_for(
            page,
            match object.target.kind {
                ObjectKind::Text => Target::Block(object.target.index),
                ObjectKind::Added => Target::Added(object.target.index),
                ObjectKind::Image => Target::Image(object.target.index),
            },
        )
    }
    fn page_ui(
        &mut self,
        ui: &mut egui::Ui,
        page: usize,
        p: &PageInfo,
        surfaces: &mut Vec<Rect>,
    ) -> bool {
        let size = Vec2::new(p.width, p.height);
        let (rect, response) = ui.allocate_exact_size(
            size * self.zoom,
            if self.tool == Tool::Hand
                || ui.input(|i| i.pointer.button_down(egui::PointerButton::Middle))
            {
                egui::Sense::click()
            } else {
                egui::Sense::click_and_drag()
            },
        );
        if self.jump == Some(page) {
            ui.scroll_to_rect(
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), 1.)),
                Some(egui::Align::TOP),
            );
            self.jump = None;
        }
        if !ui.is_rect_visible(rect) {
            return false;
        }
        surfaces.push(rect);
        if self.tool == Tool::Move
            && response.hovered()
            && !self.printing.open
            && self.recognition.is_none()
            && self.image_crop.is_none()
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        }
        self.inventory(page);
        ui.painter().add(
            egui::epaint::Shadow {
                offset: [0, 3],
                blur: 13,
                spread: 0,
                color: Color32::from_black_alpha(32),
            }
            .as_shape(rect, 1.),
        );
        ui.painter().rect_filled(rect, 1., Color32::WHITE);
        let mut texture = self.raster.frames.get(&page).map(|f| f.texture.clone());
        if let Some(t) = self.marquee.page_texture(page) {
            texture = Some(t.clone());
        }
        if let Some(g) = self.drawing.drag.as_ref().filter(|g| g.page == page) {
            if let Some(t) = g.background.as_ref().and_then(|b| b.texture.as_ref()) {
                texture = Some(t.clone());
            }
        }
        if let Some(i) = &self.inline {
            if i.selection.page == page {
                if let Some(t) = &i.background.texture {
                    texture = Some(t.clone());
                }
            }
        }
        if let Some(d) = &self.drag {
            if d.selection.page == page && !keeps_native_text_raster(d, ui, self.zoom) {
                if let Some(t) = d
                    .text_preview
                    .as_ref()
                    .and_then(|i| i.background.texture.as_ref())
                {
                    texture = Some(t.clone());
                }
            }
        }
        if let Some(d) = self.drag.as_mut().filter(|d| d.selection.page == page)
            && let Some(layer) = &mut d.layer
        {
            let _ = layer.poll(ui.ctx());
        }
        if let Some(texture) = texture {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        let screen = |r: Rect, zoom: f32| {
            Rect::from_min_max(
                rect.min + r.min.to_vec2() * zoom,
                rect.min + r.max.to_vec2() * zoom,
            )
        };
        let glyph_rect =
            |r: [f32; 4]| Rect::from_min_max(Pos2::new(r[0], r[1]), Pos2::new(r[2], r[3]));
        if let Some(t) = self.text.get(&page) {
            for (_, range) in self.hits.iter().filter(|(n, _)| self.search && *n == page) {
                for r in t.line_rects(range.clone()) {
                    ui.painter().rect_filled(
                        screen(glyph_rect(r), self.zoom),
                        0.,
                        Color32::from_rgba_unmultiplied(255, 210, 0, 95),
                    );
                }
            }
            if let Some((n, a, b)) = self.text_selection {
                if n == page {
                    for r in t.line_rects(a.min(b)..a.max(b) + 1) {
                        ui.painter().rect_filled(
                            screen(glyph_rect(r), self.zoom),
                            0.,
                            Color32::from_rgba_unmultiplied(61, 113, 255, 72),
                        );
                    }
                }
            }
        }
        self.image_page_menu(ui, page, p, rect, &response);
        if self.image_crop_canvas(ui, page, rect) {
            return true;
        }
        if self.workspace == Workspace::Edit
            && matches!(
                self.tool,
                Tool::Draw | Tool::Select | Tool::Edit | Tool::Text
            )
            && (response.double_clicked()
                || (response.clicked() && self.tool != Tool::Select && self.drawing.mode.is_none()))
            && let Some(pos) = response.interact_pointer_pos()
        {
            let q = (pos - rect.min) / self.zoom;
            let point = Pos2::new(q.x, q.y);
            if let Some(cell) = self.table_cell(page, p, point) {
                let existing = self
                    .hit(page, p, point)
                    .filter(|s| !s.is_image)
                    .or_else(|| {
                        let target = self
                            .objects
                            .get(&page)?
                            .iter()
                            .find(|o| {
                                let center = p.user_to_view(
                                    ((o.rect[0] + o.rect[2]) / 2.) as f32,
                                    ((o.rect[1] + o.rect[3]) / 2.) as f32,
                                );
                                (o.target.kind == ObjectKind::Text
                                    || (o.target.kind == ObjectKind::Added
                                        && o.content_type == "text"))
                                    && cell.contains(Pos2::new(center[0], center[1]))
                            })?
                            .target;
                        self.selection_for(
                            page,
                            match target.kind {
                                ObjectKind::Text => Target::Block(target.index),
                                ObjectKind::Added => Target::Added(target.index),
                                ObjectKind::Image => return None,
                            },
                        )
                    });
                let selection = existing.unwrap_or_else(|| {
                    Selection::text(
                        page,
                        Target::New,
                        [
                            cell.left() as f64,
                            (p.height - cell.bottom()) as f64,
                            cell.right() as f64,
                            (p.height - cell.top()) as f64,
                        ],
                        String::new(),
                        (cell.height() as f64 / 2.).clamp(6., 14.),
                        [0.; 3],
                        false,
                    )
                });
                self.begin_text(ui.ctx(), selection);
                if self.inline.is_some() {
                    self.tool = Tool::Edit;
                    self.drawing.selected.clear();
                    self.drawing.mode = None;
                    self.marquee.clear();
                }
                return true;
            }
        }
        if self.workspace == Workspace::Edit && self.tool == Tool::Select {
            // Give a single stroke its endpoint handles, without taking over
            // shift-click, box selection or an existing mixed group.
            if (self.marquee.idle() || response.clicked())
                && (!ui.input(|i| i.modifiers.shift) || self.drawing.drag.is_some())
                && self.drawing_capture(ui, page, p, rect, &response)
            {
                self.marquee.clear();
                self.drawing.mode = None;
                self.drawing_canvas(ui, page, p, rect, &response);
                return true;
            }
            self.mixed_canvas(ui, page, p, rect, &response);
            return true;
        }
        if self.workspace == Workspace::Edit
            && self.tool == Tool::Edit
            && self.mixed_edit_capture(ui, page, p, rect, &response)
        {
            if !self.finish_text() {
                return true;
            }
            self.mixed_canvas(ui, page, p, rect, &response);
            return true;
        }
        if self.tool == Tool::Draw
            || (self.workspace == Workspace::Edit
                && matches!(self.tool, Tool::Edit | Tool::Select | Tool::Move)
                && self.drawing_capture(ui, page, p, rect, &response))
        {
            if self.tool != Tool::Draw {
                self.drawing.mode = None;
            }
            self.drawing_canvas(ui, page, p, rect, &response);
            return true;
        }
        let edit = self.workspace == Workspace::Edit
            && matches!(
                self.tool,
                Tool::Edit | Tool::Text | Tool::Image | Tool::Move | Tool::Select
            );
        let hover = response
            .hovered()
            .then(|| ui.ctx().pointer_hover_pos())
            .flatten();
        let mut hovered_bounds: Option<(Rect, bool)> = None;
        if edit && self.drag.is_none() {
            if let Some(objects) = self.objects.get(&page) {
                for object in objects {
                    let target = match object.target.kind {
                        ObjectKind::Text => Target::Block(object.target.index),
                        ObjectKind::Added => Target::Added(object.target.index),
                        ObjectKind::Image => Target::Image(object.target.index),
                    };
                    if self
                        .drag
                        .as_ref()
                        .is_some_and(|d| d.selection.page == page && d.selection.target == target)
                    {
                        continue;
                    }
                    let mut s = Selection::text(
                        page,
                        target,
                        object.rect,
                        String::new(),
                        12.,
                        [0.; 3],
                        false,
                    );
                    // Inventories use user space even for added objects.
                    s.target = Target::Block(usize::MAX);
                    let bounds = screen(s.view_rect(p), self.zoom);
                    let selected = self
                        .selected
                        .as_ref()
                        .is_some_and(|s| s.page == page && s.target == target);
                    if hover.is_some_and(|pos| bounds.expand(2.).contains(pos))
                        && hovered_bounds.is_none_or(|(old, _)| bounds.area() < old.area())
                    {
                        hovered_bounds = Some((bounds, selected));
                    }
                }
            }
        }
        if let Some((bounds, false)) = hovered_bounds {
            ui.painter().rect_stroke(
                bounds.expand(1.),
                0.,
                Stroke::new(0.8, Color32::from_rgba_unmultiplied(48, 94, 245, 75)),
                StrokeKind::Outside,
            );
        }
        let point = response.interact_pointer_pos().map(|pos| {
            Pos2::new(
                (pos.x - rect.left()) / self.zoom,
                (pos.y - rect.top()) / self.zoom,
            )
        });
        if response.drag_started_by(egui::PointerButton::Primary) && self.tool == Tool::Text {
            if let Some(start) = ui.input(|i| i.pointer.press_origin()) {
                let q = (start - rect.min) / self.zoom;
                let selection = Selection::text(
                    page,
                    Target::New,
                    [
                        q.x as f64,
                        (p.height - q.y) as f64,
                        q.x as f64,
                        (p.height - q.y) as f64,
                    ],
                    String::new(),
                    14.,
                    [0.; 3],
                    false,
                );
                self.begin_drag(ui.ctx(), selection, DragMode::Create, start);
            }
        }
        if response.drag_started() && self.tool == Tool::Move {
            if let Some(start) = ui.input(|i| i.pointer.press_origin()) {
                let q = (start - rect.min) / self.zoom;
                if let Some(s) = self.hit(page, p, Pos2::new(q.x, q.y)) {
                    self.selected = Some(s.clone());
                    self.begin_drag(ui.ctx(), s, DragMode::Move, start);
                }
            }
        }
        if self.workspace == Workspace::Read && self.tool == Tool::Select && response.clicked() {
            let previous = self.text_selection.take();
            if let Some(point) = point
                && let Some(text) = self.text.get(&page)
                && let Some(index) = text.nearest(point.x, point.y)
                && glyph_rect(text.glyphs[index].rect)
                    .expand(1. / self.zoom)
                    .contains(point)
            {
                let range = if ui.input(|i| i.modifiers.shift) {
                    previous
                        .filter(|(n, _, _)| *n == page)
                        .map(|(_, start, _)| (start, index))
                } else if response.triple_clicked() {
                    text.line_at(index)
                } else if response.double_clicked() && !text.glyphs[index].text.trim().is_empty() {
                    text.word_at(index)
                } else {
                    None
                };
                if let Some((start, end)) = range {
                    self.selected = None;
                    self.text_selection = Some((page, start, end));
                    ui.ctx().request_repaint();
                    return true;
                }
            }
        }
        if response.drag_started() && matches!(self.tool, Tool::Select | Tool::Highlight) {
            if let Some(pos) = ui.input(|i| i.pointer.press_origin()) {
                let q = (pos - rect.min) / self.zoom;
                if let Some(index) = self.text.get(&page).and_then(|t| t.nearest(q.x, q.y)) {
                    self.text_selection = Some((page, index, index));
                }
            }
        }
        if response.dragged() && matches!(self.tool, Tool::Select | Tool::Highlight) {
            if let Some(point) = point {
                if let Some(index) = self
                    .text
                    .get(&page)
                    .and_then(|t| t.nearest(point.x, point.y))
                {
                    if let Some((n, a, _)) = self.text_selection {
                        self.text_selection = Some((n, a, index));
                    }
                }
            }
        }
        if response.drag_stopped() && self.tool == Tool::Highlight && self.permit() {
            if let Some((n, a, b)) = self.text_selection {
                if let (Some(e), Some(t)) = (&mut self.editor, self.text.get(&n)) {
                    let result = e.toggle_highlight(n, t, a.min(b)..a.max(b) + 1);
                    self.changed(result, n);
                }
            }
        }
        if response.clicked() && self.drag.is_none() && self.tool != Tool::Hand {
            if let Some(point) = point {
                if self.inline.as_ref().is_some_and(|i| {
                    !i.committed
                        && i.selection.page == page
                        && i.screen
                            .contains(response.interact_pointer_pos().unwrap_or(Pos2::ZERO))
                }) {
                    return true;
                }
                // Rebuilding or removing a paragraph can renumber the next one.
                // Hit-test only after committing the previous text transaction.
                if self
                    .inline
                    .as_ref()
                    .is_some_and(|i| !i.committed && i.changed())
                {
                    if !self.finish_text() {
                        return true;
                    }
                    self.inventory(page);
                }
                if response.double_clicked()
                    && self.workspace == Workspace::Edit
                    && self.tool == Tool::Edit
                {
                    let image = self
                        .selected
                        .clone()
                        .filter(|s| s.is_image && s.page == page)
                        .or_else(|| self.hit(page, p, point).filter(|s| s.is_image));
                    if let Some(s) = image {
                        self.start_automatic_recognition(ui.ctx(), s);
                        return true;
                    }
                }
                self.marquee.clear();
                if self.tool == Tool::Image {
                    self.place_image(page, p, point);
                } else if self.tool == Tool::Comment {
                    if let Some(s) = self
                        .hit(page, p, point)
                        .filter(|s| matches!(s.target, Target::Comment(_)))
                    {
                        if self.finish_text() {
                            self.selected = Some(s);
                        }
                    } else {
                        self.place_comment(page, p, point);
                    }
                } else if let Some(s) = self.selected.clone().filter(|s| {
                    matches!(s.target, Target::New)
                        && s.page == page
                        && s.view_rect(p).contains(point)
                }) {
                    self.begin_text(ui.ctx(), s);
                } else if let Some(s) = self.hit(page, p, point) {
                    if !self.finish_text() {
                        return true;
                    }
                    self.selected = Some(s.clone());
                    if matches!(self.tool, Tool::Edit | Tool::Text) && !s.is_image {
                        let relative = point - s.view_rect(p).min;
                        self.begin_text(ui.ctx(), s);
                        if let Some(inline) = &mut self.inline {
                            inline.initial_pointer = Some(relative);
                        }
                    }
                } else {
                    self.deselect();
                }
            }
        }
        // Draw the actual source-free inline text, with no box fill, margin or new bubble.
        if let Some(i) = &mut self.inline {
            if i.selection.page == page {
                if i.draw(ui, rect, self.zoom).is_some() {
                    self.selected = Some(i.selection.clone());
                }
            }
        }
        // Position the glyphs and the handles from the same pointer sample.
        self.update_drag(ui, page);
        if let Some(d) = self
            .drag
            .as_ref()
            .filter(|d| d.selection.page == page && d.selection.is_image && d.source.is_positive())
        {
            let screen = |pt: Pos2| rect.min + pt.to_vec2() * self.zoom;
            let from = Rect::from_min_max(screen(d.source.min), screen(d.source.max));
            let to = Rect::from_min_max(screen(d.current.min), screen(d.current.max));
            if let Some((bg, layer)) = d.layer.as_ref().and_then(|l| l.textures()) {
                let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.));
                painter.image(bg, rect, uv, Color32::WHITE);
                painter.image(layer, marquee::map_rect(rect, from, to), uv, Color32::WHITE);
            } else if let Some(frame) = self.raster.frames.get(&page) {
                marquee::drag_pixels(
                    ui,
                    frame.texture.id(),
                    rect,
                    from,
                    to,
                    d.source_quad
                        .unwrap_or_else(|| marquee::corners(d.source))
                        .map(screen),
                );
            }
        }

        if let Some(d) = &mut self.drag
            && d.selection.page == page
            && !keeps_native_text_raster(d, ui, self.zoom)
            && let Some(preview) = &mut d.text_preview
        {
            if matches!(d.mode, DragMode::Move) {
                preview.draw_at(
                    ui,
                    rect,
                    self.zoom,
                    Some((d.current.min - d.source.min) * self.zoom),
                );
            } else if let Some(galley) = preview.layout(
                ui,
                &preview.selection.draft,
                self.zoom,
                d.current.width().max(4.) * self.zoom,
            ) {
                ui.painter().with_clip_rect(rect).galley(
                    screen(d.current, self.zoom).min,
                    galley,
                    Color32::BLACK,
                );
            }
        }
        if let Some(s) = self.selected.clone().filter(|s| s.page == page) {
            if !matches!(s.target, Target::Highlight(_) | Target::Comment(_)) && edit {
                let local = self
                    .drag
                    .as_ref()
                    .filter(|d| d.selection.page == page)
                    .map_or_else(|| s.view_rect(p), |d| d.current);
                let outline = self
                    .inline
                    .as_ref()
                    .filter(|i| {
                        i.selection.page == page
                            && i.selection.target == s.target
                            && !i.screen.is_negative()
                    })
                    .map_or_else(|| screen(local, self.zoom), |i| i.screen);
                self.frame_controls(ui, s, outline, rect);
            }
        }

        true
    }
    fn frame_controls(&mut self, ui: &mut egui::Ui, s: Selection, outline: Rect, page_rect: Rect) {
        let rotated = s.is_image.then(|| self.image_frame(ui.ctx(), &s)).flatten();
        let corners = rotated.map_or_else(
            || marquee::corners(outline),
            |quad| {
                if let Some(drag) = self.drag.as_ref().filter(|drag| !drag.committed) {
                    let scale = drag.current.size() / drag.source.size();
                    quad.map(|point| {
                        page_rect.min
                            + (drag.current.min.to_vec2() + (point - drag.source.min) * scale)
                                * self.zoom
                    })
                } else {
                    quad.map(|point| page_rect.min + point.to_vec2() * self.zoom)
                }
            },
        );
        marquee::quad_stroke(ui, corners, 1.3);
        if s.is_image && self.drag.is_none() {
            let (_, angle) = marquee::rotation_handle(
                ui,
                egui::Id::new(("image-rotation", s.page)),
                corners,
                self.locale,
            );
            if let Some(angle) = angle {
                self.rotate_objects(s.page, Some(s), angle);
                return;
            }
        }
        for (index, corner) in corners.into_iter().enumerate() {
            ui.painter().circle_filled(corner, 3.5, Color32::WHITE);
            ui.painter()
                .circle_stroke(corner, 3.5, Stroke::new(1.5, icons::ACCENT));
            let response = ui.interact(
                Rect::from_center_size(corner, Vec2::splat(15.)),
                egui::Id::new(("resize", s.page, format!("{:?}", s.target), index)),
                egui::Sense::click_and_drag(),
            );
            self.block_frame_menu(ui, &response, &s);
            if response.hovered()
                || self.drag.as_ref().is_some_and(|drag| {
                    !drag.committed && matches!(drag.mode, DragMode::Corner(i) | DragMode::OrientedCorner(i, _) if i == index)
                })
            {
                ui.ctx().set_cursor_icon(marquee::resize_cursor(corners, index));
            }
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(start) = ui.input(|i| i.pointer.press_origin()) {
                    self.begin_drag(
                        ui.ctx(),
                        s.clone(),
                        rotated.map_or(DragMode::Corner(index), |quad| {
                            DragMode::OrientedCorner(index, quad)
                        }),
                        start,
                    );
                }
            }
        }
        let edges = [
            Rect::from_min_max(
                Pos2::new(outline.left() + 10., outline.top() - 6.),
                Pos2::new(outline.right() - 10., outline.top() + 4.),
            ),
            Rect::from_min_max(
                Pos2::new(outline.left() + 10., outline.bottom() - 4.),
                Pos2::new(outline.right() - 10., outline.bottom() + 6.),
            ),
            Rect::from_min_max(
                Pos2::new(outline.left() - 6., outline.top() + 10.),
                Pos2::new(outline.left() + 4., outline.bottom() - 10.),
            ),
            Rect::from_min_max(
                Pos2::new(outline.right() - 4., outline.top() + 10.),
                Pos2::new(outline.right() + 6., outline.bottom() - 10.),
            ),
        ];
        let edges = if rotated.is_some() {
            std::array::from_fn(|i| {
                Rect::from_center_size(corners[i].lerp(corners[(i + 1) % 4], 0.5), Vec2::splat(13.))
            })
        } else {
            edges
        };
        for (index, edge) in edges.into_iter().enumerate() {
            if !edge.is_positive() {
                continue;
            }
            let response = ui.interact(
                edge,
                egui::Id::new(("move-edge", s.page, index)),
                egui::Sense::click_and_drag(),
            );
            self.block_frame_menu(ui, &response, &s);
            if response.hovered() {
                ui.ctx().set_cursor_icon(moving_cursor(ui.ctx()));
            }
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(start) = ui.input(|i| i.pointer.press_origin()) {
                    self.begin_drag(ui.ctx(), s.clone(), DragMode::Move, start);
                }
            }
        }
        if s.is_image || self.tool == Tool::Move {
            let recognize =
                s.is_image && self.workspace == Workspace::Edit && self.tool == Tool::Edit;
            let response = ui.interact(
                outline.shrink(7.),
                egui::Id::new(("move-body", s.page)),
                if recognize {
                    egui::Sense::click_and_drag()
                } else {
                    egui::Sense::drag()
                },
            );
            // Once selected, the image owns pointer events above the page. Handle
            // its double-click here as well, while keeping ordinary dragging.
            if recognize && response.double_clicked() && self.drag.is_none() {
                self.start_automatic_recognition(ui.ctx(), s);
                return;
            }
            if response.hovered() {
                ui.ctx().set_cursor_icon(moving_cursor(ui.ctx()));
            }
            if response.drag_started() {
                if let Some(start) = ui.input(|i| i.pointer.press_origin()) {
                    self.begin_drag(ui.ctx(), s, DragMode::Move, start);
                }
            }
        }
    }
    fn begin_drag(&mut self, ctx: &egui::Context, s: Selection, mode: DragMode, start: Pos2) {
        let editing = self
            .inline
            .as_ref()
            .is_some_and(|i| i.selection.page == s.page && i.selection.target == s.target);
        let clean_page = self
            .inline
            .as_ref()
            .filter(|_| editing)
            .and_then(|i| i.background.texture.clone());
        if !self.finish_text() || !self.permit() {
            return;
        }
        // Formatting may turn an added text object into a native rich block.
        // Follow the committed selection, not an index that now names a neighbour.
        let s = if editing {
            let Some(selected) = self.selected.clone() else {
                return;
            };
            selected
        } else {
            self.selection_for(s.page, s.target).unwrap_or(s)
        };
        let Some(e) = &self.editor else { return };
        let Some(p) = e.info.pages.get(s.page) else {
            return;
        };
        let source = s.view_rect(p);
        // A composed page crop would drag unrelated drawings, text and
        // backgrounds. Only the editable glyphs belong to this gesture.
        let text_preview = if matches!(s.target, Target::Block(_) | Target::Added(_)) && !s.is_image
        {
            let mut input = s.clone();
            if let (DragMode::Corner(_), Target::Block(index)) = (mode, s.target)
                && let Some(source) = e
                    .text_formatting(s.page, index)
                    .and_then(|data| data.resize_source)
            {
                input.draft = source;
            }
            match inline::Inline::new(
                ctx,
                e,
                input,
                (self.zoom * ctx.pixels_per_point()).clamp(0.25, 4.),
            ) {
                Ok(mut preview) => {
                    preview.reflow = matches!(mode, DragMode::Corner(_));
                    preview.background.texture = clean_page;
                    Some(preview)
                }
                Err(error) => {
                    self.message = Some(error);
                    return;
                }
            }
        } else {
            None
        };
        let source_quad = s.is_image.then(|| self.image_frame(ctx, &s)).flatten();
        let layer = if s.is_image {
            let target = match s.target {
                Target::Added(i) => Some((ObjectKind::Added, i)),
                Target::Image(i) => Some((ObjectKind::Image, i)),
                _ => None,
            };
            target.and_then(|(kind, index)| {
                Self::prepare_layer(
                    ctx,
                    e,
                    s.page,
                    vec![pdfnorris::selection::Target::Object(
                        pdfcraft_edit::ObjectTarget { kind, index },
                    )],
                    self.zoom,
                )
            })
        } else {
            None
        };
        self.drag = Some(Drag {
            selection: s.clone(),
            mode,
            start,
            source,
            current: source,
            committed: false,
            text_preview,
            layer,
            source_quad,
        });
        self.inline = None;
        self.selected = Some(s);
        ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("direct-text")));
    }
    fn update_drag(&mut self, ui: &egui::Ui, page: usize) {
        let Some(d) = &mut self.drag else { return };
        if d.selection.page != page || d.committed {
            return;
        }
        let released = ui.input(|i| {
            i.pointer.button_released(egui::PointerButton::Primary) || !i.pointer.primary_down()
        });
        let mut text_rows = None;
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            let delta = (pos - d.start) / self.zoom;
            d.current = drag_rect(
                d.source,
                d.mode,
                delta,
                d.selection.is_image && self.lock_aspect,
            );
            if matches!(d.mode, DragMode::Corner(_))
                && let Some(preview) = &mut d.text_preview
                && let Some(galley) = {
                    preview.reflow = !matches!(d.selection.target, Target::Block(_))
                        || preview.selection.draft != d.selection.draft
                        || d.current.width() + 0.05 < d.source.width();
                    preview.layout(
                        ui,
                        &preview.selection.draft,
                        self.zoom,
                        d.current.width().max(4.) * self.zoom,
                    )
                }
            {
                d.current.max.y = if preview.reflow {
                    d.current.min.y + galley.size().y / self.zoom
                } else {
                    d.current.min.y + d.source.height()
                };
                if released && matches!(d.selection.target, Target::Block(_)) {
                    text_rows = inline::Inline::layout_lines(&galley, &preview.selection.draft);
                }
            }
        }
        if released {
            let Some(mut drag) = self.drag.take() else {
                return;
            };
            let before = self.editor.as_ref().map(Editor::revision);
            self.transform_with_text_rows(
                drag.selection.clone(),
                drag.current,
                text_rows.as_deref(),
            );
            if matches!(drag.mode, DragMode::Create) {
                if let Some(selection) = self.selected.clone() {
                    self.begin_text(ui.ctx(), selection);
                    if let (Some(inline), Some(editor)) = (&mut self.inline, &self.editor) {
                        inline.match_nearby_text(editor);
                        self.selected = Some(inline.selection.clone());
                    }
                }
            }
            if self.editor.as_ref().map(Editor::revision) != before {
                drag.committed = true;
                self.drag = Some(drag);
            }
        }
    }
    fn place_image(&mut self, page: usize, p: &PageInfo, point: Pos2) {
        let Some(path) = self.image_path.clone() else {
            return;
        };
        if !self.permit() {
            return;
        }
        let bytes = match pdfnorris::files::read(&path) {
            Ok(b) => b,
            Err(e) => {
                self.message = Some(e);
                return;
            }
        };
        let mut scratch = pdfcraft_cos::Document::new_empty();
        let natural =
            match pdfcraft_create::image_xobject(&mut scratch, &path.to_string_lossy(), &bytes) {
                Ok((_, size)) => size,
                Err(e) => {
                    self.message = Some(e.to_string());
                    return;
                }
            };
        let w = 180.0_f64.min((p.width - point.x).max(20.) as f64);
        let h = w * natural.1 / natural.0.max(0.01);
        let x = point.x as f64;
        let y = (p.height - point.y) as f64;
        if let Some(e) = &mut self.editor {
            let index = e.added(page).len();
            let result = e.image_bytes(
                page,
                [x, y - h, x + w, y],
                &path.to_string_lossy(),
                &bytes,
                None,
            );
            if self.changed(result, page) {
                self.tool = Tool::Edit;
                self.selected = self.selection_for(page, Target::Added(index));
            }
        }
    }
}
/// Page gaps remain in screen points while page contents scale.
fn zoom_offset(
    offset: Vec2,
    pointer: Vec2,
    viewport: Vec2,
    old: f32,
    new: f32,
    pages: &[Vec2],
) -> Vec2 {
    let width = viewport.x;
    let y = offset.y + pointer.y;
    let mut old_top = if pages.len() == 1 {
        ((viewport.y - pages[0].y * old) / 2.).max(0.)
    } else {
        0.
    };
    let mut new_top = if pages.len() == 1 {
        ((viewport.y - pages[0].y * new) / 2.).max(0.)
    } else {
        0.
    };
    for p in pages {
        if y <= old_top + p.y * old + 20. {
            let within = (y - old_top).min(p.y * old);
            let gap = (y - old_top - p.y * old).max(0.);
            let old_left = ((width - 18. - p.x * old) / 2.).max(0.);
            let new_left = ((width - 18. - p.x * new) / 2.).max(0.);
            return Vec2::new(
                (new_left + (offset.x + pointer.x - old_left) * new / old - pointer.x).max(0.),
                (new_top + within * new / old + gap - pointer.y).max(0.),
            );
        }
        old_top += p.y * old + 20.;
        new_top += p.y * new + 20.;
    }
    offset * new / old
}
// When only the right edge expands, kerning and decorations should remain
// the exact PDF raster while the frame follows the pointer.
fn keeps_native_text_raster(drag: &Drag, ui: &egui::Ui, zoom: f32) -> bool {
    if !matches!(drag.selection.target, Target::Block(_))
        || !matches!(drag.mode, DragMode::Corner(_))
        || drag
            .text_preview
            .as_ref()
            .is_some_and(|preview| preview.selection.draft != drag.selection.draft)
    {
        return false;
    }
    let frame = if drag.committed {
        drag.current
    } else {
        ui.input(|input| input.pointer.interact_pos())
            .map_or(drag.current, |position| {
                drag_rect(
                    drag.source,
                    drag.mode,
                    (position - drag.start) / zoom,
                    false,
                )
            })
    };
    (frame.min - drag.source.min).length_sq() <= 0.0025 && frame.width() >= drag.source.width()
}

pub(super) fn drag_rect(source: Rect, mode: DragMode, delta: Vec2, proportional: bool) -> Rect {
    match mode {
        DragMode::Create => {
            let r = Rect::from_two_pos(source.min, source.min + delta);
            Rect::from_min_size(r.min, r.size().max(Vec2::splat(8.)))
        }
        DragMode::Move => source.translate(delta),
        DragMode::OrientedCorner(corner, quad) => {
            marquee::oriented_resize(source, quad, corner, delta)
        }
        DragMode::Corner(corner) => {
            let left = corner == 0 || corner == 3;
            let top = corner == 0 || corner == 1;
            let mut w = (source.width() + if left { -delta.x } else { delta.x }).max(8.);
            let mut h = (source.height() + if top { -delta.y } else { delta.y }).max(8.);
            if proportional {
                let factor = if delta.x.abs() / source.width().max(1.)
                    >= delta.y.abs() / source.height().max(1.)
                {
                    w / source.width().max(1.)
                } else {
                    h / source.height().max(1.)
                };
                w = source.width() * factor;
                h = source.height() * factor;
            }
            let x = if left {
                source.right() - w
            } else {
                source.left()
            };
            let y = if top {
                source.bottom() - h
            } else {
                source.top()
            };
            Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_the_same_pdf_point_under_pointer_after_page_gaps() {
        let pages = [Vec2::new(595., 842.); 3];
        let pointer = Vec2::new(300., 200.);
        let offset = Vec2::new(0., 1000.);
        let next = zoom_offset(offset, pointer, Vec2::new(800., 0.), 1., 2., &pages);
        // Page 2 starts at y=862, the pointer is 338pt into its contents.
        assert!((next.y + pointer.y - (842. * 2. + 20. + 338. * 2.)).abs() < 0.01);
        let old_left = (800. - 18. - 595.) / 2.;
        assert!(((next.x + pointer.x) / 2. - (pointer.x - old_left)).abs() < 0.01);
        let back = zoom_offset(next, pointer, Vec2::new(800., 0.), 2., 1., &pages);
        assert!((back - offset).length() < 0.01);
    }
    #[test]
    fn image_resize_preserves_ratio_and_opposite_corner() {
        let r = Rect::from_min_size(Pos2::new(10., 20.), Vec2::new(200., 100.));
        for corner in 0..4 {
            let n = drag_rect(r, DragMode::Corner(corner), Vec2::new(37., 19.), true);
            assert!((n.width() / n.height() - 2.).abs() < 0.001);
            let opposite = (corner + 2) % 4;
            let old = [
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
            ][opposite];
            let new = [
                n.left_top(),
                n.right_top(),
                n.right_bottom(),
                n.left_bottom(),
            ][opposite];
            assert_eq!(old, new);
        }
    }
}

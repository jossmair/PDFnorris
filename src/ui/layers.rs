use super::*;
use pdfcraft_edit::images::layers::{Order, Source, reorder};

impl App {
    pub(super) fn image_layers(&mut self, ui: &mut egui::Ui, s: &Selection) {
        use i18n::Locale::*;
        let labels = match self.locale {
            French => [
                "Superposition",
                "Mettre au premier plan",
                "Avancer d’un cran",
                "Reculer d’un cran",
                "Mettre à l’arrière-plan",
            ],
            English => [
                "Layer order",
                "Bring to front",
                "Bring forward",
                "Send backward",
                "Send to back",
            ],
            Spanish => [
                "Orden",
                "Traer al frente",
                "Adelantar un nivel",
                "Retroceder un nivel",
                "Enviar al fondo",
            ],
            Italian => [
                "Ordine",
                "Porta in primo piano",
                "Porta avanti",
                "Porta indietro",
                "Porta in secondo piano",
            ],
            German => [
                "Anordnung",
                "In den Vordergrund",
                "Eine Ebene nach vorne",
                "Eine Ebene nach hinten",
                "In den Hintergrund",
            ],
        };
        ui.add_space(6.);
        ui.label(labels[0]);
        ui.horizontal_wrapped(|ui| {
            for (i, (order, icon)) in [
                (
                    Order::Front,
                    egui::include_image!("../../assets/palette/layer-0.png"),
                ),
                (
                    Order::Forward,
                    egui::include_image!("../../assets/palette/layer-1.png"),
                ),
                (
                    Order::Backward,
                    egui::include_image!("../../assets/palette/layer-2.png"),
                ),
                (
                    Order::Back,
                    egui::include_image!("../../assets/palette/layer-3.png"),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let label = labels[i + 1];
                let response = ui
                    .add(
                        egui::Button::image(icons::sampled(
                            ui.ctx(),
                            icon,
                            Vec2::splat(25.),
                            false,
                        ))
                        .frame_when_inactive(false)
                        .min_size(Vec2::splat(34.)),
                    )
                    .on_hover_text(label)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                });
                if response.clicked() {
                    self.order_image(s, order);
                }
            }
        });
    }
    pub(super) fn order_image(&mut self, s: &Selection, order: Order) {
        let mut source = match s.target {
            Target::Added(i) => Source::Added(i),
            Target::Image(i) => Source::Native(i),
            _ => return,
        };
        if !self.permit() {
            return;
        }
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        let before = editor.revision();
        let mut unchanged = false;
        let result = editor.change(false, |doc| {
            let Some(updated) = reorder(doc, s.page, source, order).map_err(|e| e.to_string())?
            else {
                // Abort the transaction before it creates an empty undo step.
                unchanged = true;
                return Err("Ordre inchangé".into());
            };
            source = updated;
            Ok(())
        });
        if unchanged || !self.changed(result, s.page) {
            return;
        }
        let target = match source {
            Source::Added(i) => Target::Added(i),
            Source::Native(i) => Target::Image(i),
        };
        let Some(next) = self.selection_for(s.page, target) else {
            self.selected = None;
            self.marquee.clear();
            return;
        };
        let rect = next.view_rect(&self.editor.as_ref().unwrap().info.pages[s.page]);
        self.follow_rotation(
            s.page,
            before,
            self.object_rotation_targets(Some(s)),
            self.object_rotation_targets(Some(&next)),
            rect,
            rect,
        );
        if !self.marquee.selected.is_empty() {
            self.marquee.clear();
            let (kind, index) = match source {
                Source::Added(i) => (ObjectKind::Added, i),
                Source::Native(i) => (ObjectKind::Image, i),
            };
            self.marquee.selected=self.editor.as_ref().unwrap().selection_items(s.page).unwrap_or_default().into_iter().filter(|item| matches!(item.target,pdfnorris::selection::Target::Object(t) if t.kind==kind && t.index==index)).collect();
        }
        self.selected = Some(next);
    }
}

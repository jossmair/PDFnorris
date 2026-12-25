//! Document-space rectangular selection, with one history step for a mixed move.
use super::*;
use pdfnorris::selection::{Item, Target as MixedTarget};
use std::sync::mpsc::{self, Receiver};

#[derive(Default)]
pub(super) struct State {
    pub selected: Vec<Item>,
    pub page: usize,
    cache: HashMap<usize, (Arc<Vec<u8>>, Vec<Item>)>,
    gesture: Option<Gesture>,
    preview: Option<Preview>,
}
enum Gesture {
    Resize {
        start: Pos2,
        corner: usize,
        current: Rect,
        proportional: bool,
    },
    Box {
        start: Pos2,
        current: Pos2,
        add: bool,
    },
    Move {
        start: Pos2,
        delta: Vec2,
    },
}
type PreviewResult = Result<(pdfcraft_render::RenderedPage, Vec<u8>)>;
pub(super) struct Preview {
    rx: Option<Receiver<PreviewResult>>,
    background: Option<egui::TextureHandle>,
    layer: Option<egui::TextureHandle>,
    offset: Vec2,
    resized: Option<(Rect, Rect)>,
    committed: bool,
}
fn bounds(item: &Item, p: &PageInfo) -> Rect {
    let a = p.user_to_view(item.rect[0] as f32, item.rect[1] as f32);
    let b = p.user_to_view(item.rect[2] as f32, item.rect[3] as f32);
    Rect::from_two_pos(Pos2::new(a[0], a[1]), Pos2::new(b[0], b[1]))
}
pub(super) fn corners(rect: Rect) -> [Pos2; 4] {
    [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ]
}

fn corner_at(points: [Pos2; 4], point: Pos2) -> Option<usize> {
    points
        .iter()
        .position(|corner| (*corner - point).length_sq() <= 64.)
}

pub(super) fn resize_cursor(points: [Pos2; 4], corner: usize) -> egui::CursorIcon {
    let diagonal = points[corner] - points[(corner + 2) % 4];
    if diagonal.x * diagonal.y >= 0. {
        egui::CursorIcon::ResizeNwSe
    } else {
        egui::CursorIcon::ResizeNeSw
    }
}

pub(super) fn quad_stroke(ui: &egui::Ui, points: [Pos2; 4], width: f32) {
    ui.painter().add(egui::Shape::closed_line(
        points.to_vec(),
        Stroke::new(width, icons::ACCENT),
    ));
}

pub(super) fn quad_bounds(points: [Pos2; 4]) -> Rect {
    points.into_iter().fold(Rect::NOTHING, |bounds, point| {
        bounds.union(Rect::from_min_max(point, point))
    })
}

pub(super) fn oriented_resize(source: Rect, frame: [Pos2; 4], corner: usize, delta: Vec2) -> Rect {
    let anchor = frame[(corner + 2) % 4];
    let diagonal = frame[corner] - anchor;
    let scale = (1. + delta.dot(diagonal) / diagonal.length_sq().max(1.))
        .max(8. / source.width().min(source.height()).max(8.));
    Rect::from_min_max(
        anchor + (source.min - anchor) * scale,
        anchor + (source.max - anchor) * scale,
    )
}

pub(super) fn map_rect(rect: Rect, from: Rect, to: Rect) -> Rect {
    let scale = to.size() / from.size();
    Rect::from_min_max(
        to.min + (rect.min - from.min) * scale,
        to.min + (rect.max - from.min) * scale,
    )
}

pub(super) fn rotation_matrix(
    page: &PageInfo,
    center: Pos2,
    angle: f32,
) -> pdfcraft_content::Matrix {
    let [x, y] = page.view_to_user(center.x, center.y).map(f64::from);
    let (sin, cos) = (-f64::from(angle)).sin_cos();
    pdfcraft_content::Matrix([
        cos,
        sin,
        -sin,
        cos,
        x - cos * x + sin * y,
        y - sin * x - cos * y,
    ])
}

/// The offset grip leaves the actual corner available for resize.
pub(super) fn rotation_handle(
    ui: &mut egui::Ui,
    id: egui::Id,
    outline: [Pos2; 4],
    locale: i18n::Locale,
) -> (bool, Option<f32>) {
    let corner = outline[2];
    let center = outline[0].lerp(outline[2], 0.5);
    let [a, b, c, d] = outline;
    rotation_grip(ui, id, center, corner, &[a, b, c, d, a], locale)
}

pub(super) fn rotation_grip(
    ui: &mut egui::Ui,
    id: egui::Id,
    center: Pos2,
    corner: Pos2,
    outline: &[Pos2],
    locale: i18n::Locale,
) -> (bool, Option<f32>) {
    let clip = ui.clip_rect();
    let offset = |end, limit| if end + 28. <= limit { 16. } else { -16. };
    let grip = corner
        + Vec2::new(
            offset(corner.x, clip.right()),
            offset(corner.y, clip.bottom()),
        );
    let response = ui
        .interact(
            Rect::from_center_size(grip, Vec2::splat(23.)),
            id,
            egui::Sense::drag(),
        )
        .on_hover_text(locale.text("Rotation"));
    let engaged = response.is_pointer_button_down_on() || response.drag_stopped();
    let angle = if engaged {
        ui.input(|input| {
            let from = input.pointer.press_origin().unwrap_or(grip) - center;
            let to = input.pointer.interact_pos()? - center;
            if to.length_sq() < 4. {
                return None;
            }
            let angle = (from.x * to.y - from.y * to.x).atan2(from.dot(to));
            let step = std::f32::consts::PI / 12.;
            Some(if input.modifiers.shift {
                (angle / step).round() * step
            } else {
                angle
            })
        })
    } else {
        None
    };
    let painter = ui.painter();
    painter.line_segment([corner, grip], Stroke::new(1., icons::ACCENT));
    painter.circle_filled(grip, 9., Color32::WHITE);
    painter.circle_stroke(grip, 9., Stroke::new(1.25, icons::ACCENT));
    let arc: Vec<_> = (0..=12)
        .map(|i| {
            let t = -2.6 + i as f32 * 0.39;
            grip + Vec2::angled(t) * 4.
        })
        .collect();
    painter.add(egui::Shape::line(
        arc.clone(),
        Stroke::new(1.2, icons::ACCENT),
    ));
    let tip = arc[12];
    painter.line_segment(
        [tip, tip + Vec2::new(3., -2.)],
        Stroke::new(1.2, icons::ACCENT),
    );
    if response.hovered() || engaged {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    if let Some(angle) = angle.filter(|_| response.dragged()) {
        let rotate = egui::emath::Rot2::from_angle(angle);
        let points = outline
            .iter()
            .map(|&p| center + rotate * (p - center))
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(1.5, icons::ACCENT)));
    }
    let cancel_id = id.with("rotation-cancelled");
    if response.drag_started() {
        ui.ctx().data_mut(|data| data.remove::<bool>(cancel_id));
    }
    if engaged && ui.input(|i| i.key_pressed(Key::Escape)) {
        ui.ctx().data_mut(|data| data.insert_temp(cancel_id, true));
    }
    let cancelled = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(cancel_id))
        .unwrap_or(false);
    (
        engaged,
        angle.filter(|_| response.drag_stopped() && !cancelled),
    )
}

#[derive(PartialEq)]
pub(super) enum RotationTargets {
    Objects(Vec<MixedTarget>),
    Drawings(Vec<pdfnorris::drawing::Target>),
}

pub(super) struct Rotation {
    document: u64,
    revision: u64,
    page: usize,
    targets: RotationTargets,
    angle: f32,
    center: Pos2,
    original_frame: Rect,
}

pub(super) fn rotation_row(ui: &mut egui::Ui, locale: i18n::Locale, current: f32) -> Option<f32> {
    let mut angle = None;
    let committed = (current.to_degrees().round() as i32).rem_euclid(360);
    egui::Frame::new()
        .fill(Color32::from_rgb(250, 252, 255))
        .stroke(Stroke::new(1., Color32::from_rgb(222, 230, 240)))
        .corner_radius(12.)
        .inner_margin(8.)
        .show(ui, |ui| {
            ui.strong(locale.text("Rotation"));
            ui.horizontal(|ui| {
                let (dial, input) = rotation_dial(ui, locale, committed);
                let mut degrees = dial;
                let number = ui
                    .add(
                        egui::DragValue::new(&mut degrees)
                            .range(0..=359)
                            .suffix("°")
                            .speed(0.)
                            .update_while_editing(false),
                    )
                    .on_hover_text(locale.text("Angle de rotation"));
                if let Some(value) = input.or_else(|| number.changed().then_some(degrees)) {
                    angle = Some((value as f32).to_radians() - current);
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.;
                for (icon, step) in [
                    (Icon::RotationMinus, Some(-1)),
                    (Icon::RotationPlus, Some(1)),
                    (Icon::RotationOriginal, None),
                ] {
                    let enabled = step.is_some() || current.abs() > 0.0001;
                    let label = locale.text(icon.label());
                    if icons::button(ui, icon, label, false, enabled, 32.)
                        .on_hover_text(label)
                        .clicked()
                    {
                        let step_size = if ui.input(|input| input.modifiers.shift) {
                            90
                        } else {
                            1
                        };
                        angle = Some(step.map_or(-current, |delta| {
                            ((committed + delta * step_size).rem_euclid(360) as f32).to_radians()
                                - current
                        }));
                    }
                }
            });
        });
    angle
}

fn rotation_dial(ui: &mut egui::Ui, locale: i18n::Locale, committed: i32) -> (i32, Option<i32>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(80.), egui::Sense::click_and_drag());
    let response = response.on_hover_text(locale.text("Angle de rotation"));
    let center = rect.center();
    let radius = rect.width() * 0.5 - 8.;
    let held = response.is_pointer_button_down_on();
    let ended = response.drag_stopped() || response.clicked();
    let mut value = committed;
    if (held || ended)
        && let Some(point) = ui.input(|input| input.pointer.interact_pos())
    {
        let delta = point - center;
        if delta.length_sq() >= 16. {
            value = (delta.x.atan2(-delta.y).to_degrees().round() as i32).rem_euclid(360);
        }
    }
    let keyboard = if response.has_focus() {
        ui.input(|input| {
            let yes = |key| i32::from(input.key_pressed(key));
            yes(Key::ArrowRight) + yes(Key::ArrowUp) - yes(Key::ArrowLeft) - yes(Key::ArrowDown)
        })
    } else {
        0
    };
    value = (value + keyboard).rem_euclid(360);
    let accessible = ui.input(|input| {
        input
            .accesskit_action_requests(response.id, egui::accesskit::Action::SetValue)
            .filter_map(|request| match request.data {
                Some(egui::accesskit::ActionData::NumericValue(value)) if value.is_finite() => {
                    Some(value.round().clamp(0., 359.) as i32)
                }
                _ => None,
            })
            .last()
    });
    if let Some(value_from_accesskit) = accessible {
        value = value_from_accesskit;
    }
    response.widget_info(|| {
        egui::WidgetInfo::slider(true, f64::from(value), locale.text("Angle de rotation"))
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_min_numeric_value(0.);
        node.set_max_numeric_value(359.);
        node.set_numeric_value_step(1.);
        node.add_action(egui::accesskit::Action::SetValue);
    });

    let painter = ui.painter();
    painter.circle_filled(center, radius + 3., Color32::from_rgb(237, 242, 249));
    painter.circle_filled(center, radius, Color32::WHITE);
    let rim = if response.has_focus() || held {
        icons::ACCENT
    } else {
        Color32::from_rgb(206, 217, 232)
    };
    painter.circle_stroke(center, radius, Stroke::new(1.4, rim));
    let direction = |degrees: i32| {
        let (sin, cos) = (degrees as f32).to_radians().sin_cos();
        Vec2::new(sin, -cos)
    };
    for degrees in (0..360).step_by(30) {
        let ray = direction(degrees);
        let size = if degrees % 90 == 0 { 5. } else { 3. };
        painter.line_segment(
            [
                center + ray * (radius - 2. - size),
                center + ray * (radius - 2.),
            ],
            Stroke::new(1., Color32::from_rgb(117, 132, 150)),
        );
    }
    if value > 0 {
        let arc = (0..=value / 3)
            .map(|i| center + direction(i * 3) * radius)
            .chain(std::iter::once(center + direction(value) * radius))
            .collect::<Vec<_>>();
        painter.add(egui::Shape::line(arc, Stroke::new(2.2, icons::ACCENT)));
    }
    let ray = direction(value);
    painter.line_segment(
        [center, center + ray * (radius - 7.)],
        Stroke::new(2., icons::ACCENT),
    );
    painter.circle_filled(center, 3., icons::ACCENT);
    painter.circle_filled(center + ray * (radius - 2.5), 4., icons::ACCENT);
    if response.hovered() || held {
        ui.ctx().set_cursor_icon(if held {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        });
    }
    (
        value,
        (ended || keyboard != 0 || accessible.is_some()).then_some(value),
    )
}

impl App {
    pub(super) fn rotation_state(
        &self,
        page: usize,
        targets: &RotationTargets,
    ) -> Option<(f32, Pos2)> {
        let editor = self.editor.as_ref()?;
        let rotation = self.rotation.as_ref()?;
        (rotation.document == editor.instance
            && rotation.revision == editor.revision()
            && rotation.page == page
            && rotation.targets == *targets)
            .then_some((rotation.angle, rotation.center))
    }

    pub(super) fn rotated_frame(
        &self,
        page: usize,
        targets: &RotationTargets,
    ) -> Option<[Pos2; 4]> {
        let (angle, center) = self.rotation_state(page, targets)?;
        let frame = self.rotation.as_ref()?.original_frame;
        if angle.abs() < 0.0001 {
            return None;
        }
        let rotate = egui::emath::Rot2::from_angle(angle);
        Some(corners(frame).map(|p| center + rotate * (p - center)))
    }

    pub(super) fn image_frame(
        &self,
        ctx: &egui::Context,
        selection: &Selection,
    ) -> Option<[Pos2; 4]> {
        self.rotated_frame(
            selection.page,
            &self.object_rotation_targets(Some(selection)),
        )
        .or_else(|| {
            let editor = self.editor.as_ref()?;
            let (added, index) = match selection.target {
                Target::Image(index) => (false, index),
                Target::Added(index) => (true, index),
                _ => return None,
            };
            type CachedFrame = (u64, u64, usize, bool, usize, Option<[Pos2; 4]>);
            let key = (
                editor.instance,
                editor.revision(),
                selection.page,
                added,
                index,
            );
            let id = egui::Id::new("source-image-frame");
            if let Some((document, revision, page, added, index, frame)) =
                ctx.data(|data| data.get_temp::<CachedFrame>(id))
                && (document, revision, page, added, index) == key
            {
                return frame;
            }
            let frame = (|| {
                let page = editor.info.pages.get(selection.page)?;
                let images = pdfcraft_edit::page_images(&editor.doc, selection.page).ok()?;
                let image = if added {
                    let Content::Image(added) =
                        editor.added(selection.page).into_iter().nth(index)?
                    else {
                        return None;
                    };
                    let bounds = selection.view_rect(page);
                    let expected = page.view_rect_to_user([
                        bounds.left(),
                        bounds.top(),
                        bounds.right(),
                        bounds.bottom(),
                    ]);
                    images.iter().find(|image| {
                        image.object == Some(added.image)
                            && image.visible_rect.is_some_and(|rect| {
                                rect.iter()
                                    .zip(expected)
                                    .all(|(a, b)| (*a - f64::from(b)).abs() < 0.1)
                            })
                    })?
                } else {
                    images.get(index)?
                };
                // A shared or irregular clip only promises a bounding box.
                if image.is_form
                    || !image.visible_rect.is_some_and(|r| {
                        r.iter().zip(image.rect).all(|(a, b)| (*a - b).abs() < 0.1)
                    })
                {
                    return None;
                }
                let matrix = pdfcraft_content::Matrix(image.matrix);
                let frame = [(0., 1.), (1., 1.), (1., 0.), (0., 0.)].map(|(x, y)| {
                    let (x, y) = matrix.apply(x, y);
                    let [x, y] = page.user_to_view(x as f32, y as f32);
                    Pos2::new(x, y)
                });
                let edge = frame[1] - frame[0];
                (edge.x.abs() > 0.1 && edge.y.abs() > 0.1).then_some(frame)
            })();
            ctx.data_mut(|data| data.insert_temp(id, (key.0, key.1, key.2, key.3, key.4, frame)));
            frame
        })
    }

    pub(super) fn follow_rotation(
        &mut self,
        page: usize,
        before: u64,
        targets: RotationTargets,
        updated: RotationTargets,
        from: Rect,
        to: Rect,
    ) {
        let Some(editor) = &self.editor else { return };
        let Some(rotation) = self.rotation.as_mut().filter(|r| {
            r.document == editor.instance
                && r.revision == before
                && r.page == page
                && r.targets == targets
        }) else {
            return;
        };
        if !from.is_positive() || !to.is_positive() {
            return;
        }
        let scale = to.size() / from.size();
        if (scale.x - scale.y).abs() > 0.001 {
            return;
        }
        let map = |point: Pos2| to.min + (point - from.min) * scale.x;
        rotation.center = map(rotation.center);
        rotation.original_frame = Rect::from_min_max(
            map(rotation.original_frame.min),
            map(rotation.original_frame.max),
        );
        rotation.targets = updated;
        rotation.revision = editor.revision();
    }

    pub(super) fn remember_rotation(
        &mut self,
        page: usize,
        targets: RotationTargets,
        angle: f32,
        center: Pos2,
        original_frame: Rect,
    ) {
        if let Some(editor) = &self.editor {
            let angle = (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            self.rotation = Some(Rotation {
                document: editor.instance,
                revision: editor.revision(),
                page,
                targets,
                angle,
                center,
                original_frame,
            });
        }
    }

    pub(super) fn object_rotation_targets(&self, single: Option<&Selection>) -> RotationTargets {
        RotationTargets::Objects(if let Some(selection) = single {
            let kind_index = match selection.target {
                Target::Image(i) => Some((ObjectKind::Image, i)),
                Target::Added(i) => Some((ObjectKind::Added, i)),
                _ => None,
            };
            kind_index
                .into_iter()
                .map(|(kind, index)| {
                    MixedTarget::Object(pdfcraft_edit::ObjectTarget { kind, index })
                })
                .collect()
        } else {
            self.marquee
                .selected
                .iter()
                .map(|item| item.target)
                .collect()
        })
    }

    pub(super) fn object_rotation_panel(
        &mut self,
        ui: &mut egui::Ui,
        page: usize,
        single: Option<Selection>,
    ) {
        let targets = self.object_rotation_targets(single.as_ref());
        let current = self
            .rotation_state(page, &targets)
            .map_or(0., |state| state.0);
        if let Some(angle) = rotation_row(ui, self.locale, current) {
            self.rotate_objects(page, single, angle);
        }
    }
}

impl State {
    pub(super) fn is_moving(&self) -> bool {
        matches!(
            self.gesture,
            Some(Gesture::Move { .. } | Gesture::Resize { .. })
        )
    }

    #[cfg(test)]
    pub fn preview_ready(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|p| p.background.is_some() && p.layer.is_some())
    }
    pub(super) fn idle(&self) -> bool {
        self.selected.is_empty() && self.gesture.is_none()
    }
    pub fn clear(&mut self) {
        self.selected.clear();
        self.gesture = None;
        self.preview = None;
    }
    pub fn page_texture(&self, page: usize) -> Option<&egui::TextureHandle> {
        (self.page == page
            && (self
                .gesture
                .as_ref()
                .is_some_and(|g| matches!(g, Gesture::Move { .. } | Gesture::Resize { .. }))
                || self.preview.as_ref().is_some_and(|p| p.committed)))
        .then(|| self.preview.as_ref()?.background.as_ref())
        .flatten()
    }
    pub fn poll(&mut self, ctx: &egui::Context, current: bool) -> Option<String> {
        let preview = self.preview.as_mut()?;
        if preview.committed && current {
            self.preview = None;
            return None;
        }
        preview.poll(ctx)
    }
}
impl Preview {
    pub(super) fn poll(&mut self, ctx: &egui::Context) -> Option<String> {
        if let Some(result) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.rx = None;
            match result {
                Ok((background, rgba)) => {
                    let size = [background.width as usize, background.height as usize];
                    self.background = Some(ctx.load_texture(
                        "mixed-background",
                        egui::ColorImage::from_rgba_premultiplied(size, &background.rgba),
                        Default::default(),
                    ));
                    self.layer = Some(ctx.load_texture(
                        "mixed-layer",
                        egui::ColorImage::from_rgba_premultiplied(size, &rgba),
                        Default::default(),
                    ));
                }
                Err(e) => return Some(e),
            }
        }
        if self.rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        None
    }
}
impl App {
    fn mixed_inventory(&mut self, page: usize) -> Vec<Item> {
        let Some(e) = &self.editor else {
            return Vec::new();
        };
        if self
            .marquee
            .cache
            .get(&page)
            .is_none_or(|(bytes, _)| !Arc::ptr_eq(bytes, &e.bytes))
        {
            match e.selection_items(page) {
                Ok(items) => {
                    self.marquee.cache.insert(page, (e.bytes.clone(), items));
                }
                Err(error) => {
                    self.message = Some(error);
                    return Vec::new();
                }
            }
        }
        self.marquee.cache[&page].1.clone()
    }
    fn mixed_preview(&mut self, ctx: &egui::Context) {
        self.marquee.preview = None;
        if self.marquee.selected.is_empty() {
            return;
        }
        let page = self.marquee.page;
        let targets = self
            .marquee
            .selected
            .iter()
            .map(|i| i.target)
            .collect::<Vec<_>>();
        let Some(e) = &self.editor else {
            return;
        };
        self.marquee.preview = Self::prepare_layer(ctx, e, page, targets, self.zoom);
    }
    pub(super) fn prepare_layer(
        ctx: &egui::Context,
        e: &Editor,
        page: usize,
        targets: Vec<MixedTarget>,
        zoom: f32,
    ) -> Option<Preview> {
        if use_outline_gesture(e) {
            return None;
        }
        let bytes = e.bytes.clone();
        let info = e.info.pages.get(page)?;
        let scale = (zoom * ctx.pixels_per_point())
            .clamp(0.5, 2.)
            .min(1800. / info.width.max(info.height).max(1.));
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let preview = Preview {
            rx: Some(rx),
            background: None,
            layer: None,
            offset: Vec2::ZERO,
            resized: None,
            committed: false,
        };
        std::thread::spawn(move || {
            let result = pdfnorris::document::guarded(|| {
                let e = Editor::from_bytes(bytes.as_ref().clone())?;
                let render = |bytes| -> Result<_> {
                    let mut renderer =
                        pdfcraft_render::PageRenderer::new(bytes, Default::default());
                    let r = renderer.render(pdfcraft_render::RenderRequest {
                        page,
                        scale,
                        ..Default::default()
                    });
                    if let Some(error) = &r.error {
                        return Err(error.clone());
                    }
                    Ok(r)
                };
                let background = render(e.selection_preview(page, &targets, false, false)?)?;
                let white = render(e.selection_preview(page, &targets, true, false)?)?;
                let black = render(e.selection_preview(page, &targets, true, true)?)?;
                if white.rgba.len() != black.rgba.len() || white.rgba.len() != background.rgba.len()
                {
                    return Err("Aperçu de sélection indisponible.".into());
                }
                let mut rgba = black.rgba.to_vec();
                for (b, w) in rgba
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(white.rgba.as_chunks::<4>().0)
                {
                    let transparency = (0..3)
                        .map(|c| w[c].saturating_sub(b[c]))
                        .max()
                        .unwrap_or(255);
                    b[3] = 255 - transparency;
                    for c in &mut b[..3] {
                        *c = (*c).min(255 - transparency);
                    }
                }
                Ok((background, rgba))
            });
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        Some(preview)
    }
    // A box selection or Shift-click may leave one individual line.
    // A compound PDF paint must remain a group, even if its first path is a line.
    fn finish_mixed_selection(&mut self, ctx: &egui::Context, page: usize) {
        use pdfnorris::drawing::{Kind, Target as Stroke};
        self.sync_image_selection(page);
        if self.tool == Tool::Select
            && let [item] = self.marquee.selected.as_slice()
            && let MixedTarget::Paint(id) = item.target
            && let Ok(items) = self.drawing_items(page)
        {
            let mut paths = items
                .into_iter()
                .filter(|i| matches!(i.target, Stroke::Path(n, _) if n == id));
            if let Some(line) = paths.next()
                && line.drawing.kind == Kind::Line
                && paths.next().is_none()
            {
                self.marquee.clear();
                self.drawing.page = page;
                self.drawing.mode = None;
                self.drawing.selected = vec![line];
                return;
            }
        }
        self.mixed_preview(ctx);
    }

    fn sync_image_selection(&mut self, page: usize) {
        self.selected = self
            .marquee
            .selected
            .first()
            .filter(|_| self.marquee.selected.len() == 1)
            .and_then(|i| {
                let target = match i.target {
                    MixedTarget::Object(t) if t.kind == ObjectKind::Image => Target::Image(t.index),
                    MixedTarget::Object(t) if t.kind == ObjectKind::Added => Target::Added(t.index),
                    _ => return None,
                };
                self.selection_for(page, target).filter(|s| s.is_image)
            });
    }
    fn mixed_move(&mut self, ctx: &egui::Context, delta: Vec2) -> bool {
        if delta.length_sq() < 0.0001 || !self.permit() {
            return false;
        }
        let page = self.marquee.page;
        let Some(p) = self
            .editor
            .as_ref()
            .and_then(|e| e.info.pages.get(page))
            .cloned()
        else {
            return false;
        };
        let before = self.editor.as_ref().unwrap().revision();
        let original_targets = self.object_rotation_targets(None);
        let source = self
            .marquee
            .selected
            .iter()
            .fold(Rect::NOTHING, |r, i| r.union(bounds(i, &p)));
        let a = p.view_to_user(0., 0.);
        let b = p.view_to_user(delta.x, delta.y);
        let user = [(b[0] - a[0]) as f64, (b[1] - a[1]) as f64];
        let selected = self.marquee.selected.clone();
        let targets = selected.iter().map(|i| i.target).collect::<Vec<_>>();
        let result = self
            .editor
            .as_mut()
            .ok_or("Document absent.".to_string())
            .and_then(|e| e.move_selection(page, &targets, user));
        if !self.changed(result, page) {
            return false;
        }
        let inventory = self.mixed_inventory(page);
        self.marquee.selected = selected
            .iter()
            .filter_map(|old| {
                let rect = [
                    old.rect[0] + user[0],
                    old.rect[1] + user[1],
                    old.rect[2] + user[0],
                    old.rect[3] + user[1],
                ];
                inventory
                    .iter()
                    .find(|i| i.rect.iter().zip(rect).all(|(a, b)| (*a - b).abs() < 0.2))
                    .cloned()
            })
            .collect();
        self.sync_image_selection(page);
        let updated = self.object_rotation_targets(None);
        self.follow_rotation(
            page,
            before,
            original_targets,
            updated,
            source,
            source.translate(delta),
        );
        if let Some(preview) = &mut self.marquee.preview {
            preview.offset = delta;
            preview.committed = true;
        }
        ctx.request_repaint();
        true
    }
    pub(super) fn rotate_objects(&mut self, page: usize, single: Option<Selection>, angle: f32) {
        if angle.abs() < 0.002 || !self.permit() {
            return;
        }
        let mixed = single.is_none();
        let Some(editor) = &self.editor else { return };
        let Some(p) = editor.info.pages.get(page) else {
            return;
        };
        let group = single.as_ref().map_or_else(
            || {
                self.marquee
                    .selected
                    .iter()
                    .fold(Rect::NOTHING, |r, i| r.union(bounds(i, p)))
            },
            |s| s.view_rect(p),
        );
        if !group.is_positive() {
            return;
        }
        let targets = self.object_rotation_targets(single.as_ref());
        let (current, center) = self
            .rotation_state(page, &targets)
            .unwrap_or((0., group.center()));
        let original_frame = self
            .rotation_state(page, &targets)
            .and_then(|_| {
                self.rotation
                    .as_ref()
                    .map(|rotation| rotation.original_frame)
            })
            .unwrap_or(group);
        let matrix = rotation_matrix(p, center, angle);
        let RotationTargets::Objects(targets) = targets else {
            return;
        };
        let result = self
            .editor
            .as_mut()
            .unwrap()
            .transform_selection(page, &targets, matrix);
        if !self.changed(result, page) {
            return;
        }
        self.marquee.preview = None;
        if mixed {
            let inventory = self.mixed_inventory(page);
            self.marquee.selected = self
                .marquee
                .selected
                .iter()
                .filter_map(|item| {
                    let expected = matrix.bbox(item.rect);
                    inventory
                        .iter()
                        .find(|candidate| match item.target {
                            MixedTarget::Object(o) if o.kind != ObjectKind::Text => {
                                candidate.target == item.target
                            }
                            _ => {
                                std::mem::discriminant(&candidate.target)
                                    == std::mem::discriminant(&item.target)
                                    && candidate
                                        .rect
                                        .iter()
                                        .zip(expected)
                                        .all(|(a, b)| (*a - b).abs() < 0.4)
                            }
                        })
                        .cloned()
                })
                .collect();
            self.sync_image_selection(page);
        } else if let Some(s) = &single {
            self.selected = self.selection_for(page, s.target);
        }
        let updated = self.object_rotation_targets(single.as_ref());
        self.remember_rotation(page, updated, current + angle, center, original_frame);
    }

    fn mixed_resize(&mut self, p: &PageInfo, source: Rect, resized: Rect) -> bool {
        if (source.min - resized.min).length_sq() + (source.max - resized.max).length_sq() < 0.0001
            || !self.permit()
        {
            return false;
        }
        let page = self.marquee.page;
        let before = self.editor.as_ref().unwrap().revision();
        let original_targets = self.object_rotation_targets(None);
        let user = |r: Rect| {
            p.view_rect_to_user([r.left(), r.top(), r.right(), r.bottom()])
                .map(f64::from)
        };
        let from = user(source);
        let to = user(resized);
        let matrix = pdfcraft_content::Matrix(pdfcraft_edit::rect_to_rect(from, to));
        let selected = self.marquee.selected.clone();
        let targets = selected.iter().map(|item| item.target).collect::<Vec<_>>();
        let result = self
            .editor
            .as_mut()
            .unwrap()
            .resize_selection(page, &targets, from, to);
        if !self.changed(result, page) {
            return false;
        }
        let inventory = self.mixed_inventory(page);
        self.marquee.selected = selected
            .iter()
            .filter_map(|item| {
                let rect = matrix.bbox(item.rect);
                inventory
                    .iter()
                    .find(|candidate| {
                        candidate
                            .rect
                            .iter()
                            .zip(rect)
                            .all(|(a, b)| (*a - b).abs() < 0.25)
                    })
                    .cloned()
            })
            .collect();
        self.sync_image_selection(page);
        let updated = self.object_rotation_targets(None);
        self.follow_rotation(page, before, original_targets, updated, source, resized);
        if let Some(preview) = &mut self.marquee.preview {
            preview.resized = Some((source, resized));
            preview.committed = true;
        }
        true
    }

    pub(super) fn mixed_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        if self.image_crop.is_some() {
            return false;
        }
        if self.workspace != Workspace::Edit || !matches!(self.tool, Tool::Select | Tool::Edit) {
            return false;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::A)) {
            self.marquee.page = self.page;
            self.marquee.selected = self.mixed_inventory(self.page);
            self.sync_image_selection(self.page);
            self.mixed_preview(ctx);
            return true;
        }
        if self.marquee.selected.is_empty() {
            return false;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.marquee.clear();
            self.selected = None;
            return true;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete)) {
            if self.permit() {
                let page = self.marquee.page;
                let targets = self
                    .marquee
                    .selected
                    .iter()
                    .map(|i| i.target)
                    .collect::<Vec<_>>();
                let result = self
                    .editor
                    .as_mut()
                    .ok_or("Document absent.".to_string())
                    .and_then(|e| e.delete_selection(page, &targets));
                if self.changed(result, page) {
                    self.marquee.clear();
                    self.selected = None;
                }
            }
            return true;
        }
        let step = if ctx.input(|i| i.modifiers.shift) {
            10.
        } else {
            1.
        };
        for (key, delta) in [
            (Key::ArrowLeft, Vec2::new(-step, 0.)),
            (Key::ArrowRight, Vec2::new(step, 0.)),
            (Key::ArrowUp, Vec2::new(0., -step)),
            (Key::ArrowDown, Vec2::new(0., step)),
        ] {
            if ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, key) || i.consume_key(Modifiers::SHIFT, key)
            }) {
                if self.marquee.preview.as_ref().is_some_and(|p| p.committed) {
                    self.marquee.preview = None;
                }
                self.mixed_move(ctx, delta);
                self.mixed_preview(ctx);
                return true;
            }
        }
        false
    }
    pub(super) fn mixed_edit_capture(
        &self,
        ui: &egui::Ui,
        page: usize,
        p: &PageInfo,
        sheet: Rect,
        response: &egui::Response,
    ) -> bool {
        if self.drag.is_some() || !self.drawing.selected.is_empty() {
            return false;
        }
        if self.marquee.page == page
            && (self.marquee.gesture.is_some()
                || (!self.marquee.selected.is_empty() && !response.clicked()))
        {
            return true;
        }
        let Some(start) = ui.input(|i| i.pointer.press_origin()) else {
            return false;
        };
        // Character selection and the selected block's border/resize handles
        // keep their own gestures. Everywhere else, dragging selects objects.
        if self.inline.as_ref().is_some_and(|i| {
            !i.committed && i.selection.page == page && i.screen.expand(9.).contains(start)
        }) || self.selected.as_ref().is_some_and(|s| {
            s.page == page
                && Rect::from_min_max(
                    sheet.min + s.view_rect(p).min.to_vec2() * self.zoom,
                    sheet.min + s.view_rect(p).max.to_vec2() * self.zoom,
                )
                .expand(9.)
                .contains(start)
        }) {
            return false;
        }
        response.drag_started_by(egui::PointerButton::Primary)
            || (self.canvas.contains(start)
                && !sheet.contains(start)
                && start.y >= sheet.top()
                && start.y <= sheet.bottom()
                && ui.input(|i| {
                    i.pointer.primary_down()
                        && i.pointer
                            .interact_pos()
                            .is_some_and(|pos| start.distance(pos) > 6.)
                }))
    }
    pub(super) fn mixed_canvas(
        &mut self,
        ui: &mut egui::Ui,
        page: usize,
        p: &PageInfo,
        sheet: Rect,
        response: &egui::Response,
    ) {
        let mut inventory = (!self.editor.as_ref().is_some_and(use_outline_gesture))
            .then(|| self.mixed_inventory(page));
        let zoom = self.zoom;
        let local = |pos: Pos2| {
            let v = (pos - sheet.min) / zoom;
            Pos2::new(v.x, v.y)
        };
        let screen = |r: Rect| {
            Rect::from_min_max(
                sheet.min + r.min.to_vec2() * zoom,
                sheet.min + r.max.to_vec2() * zoom,
            )
        };
        let group = self
            .marquee
            .selected
            .iter()
            .fold(Rect::NOTHING, |r, i| r.union(bounds(i, p)));
        let rotated = if self.marquee.page == page && !self.marquee.selected.is_empty() {
            self.rotated_frame(page, &self.object_rotation_targets(None))
                .or_else(|| {
                    self.selected
                        .as_ref()
                        .filter(|s| s.page == page && s.is_image)
                        .and_then(|s| self.image_frame(ui.ctx(), s))
                })
        } else {
            None
        };
        let screen_point = |point: Pos2| sheet.min + point.to_vec2() * zoom;
        let handles = rotated.map_or_else(
            || corners(screen(group).expand(3.)),
            |quad| quad.map(screen_point),
        );
        let rotation_active =
            if self.marquee.page == page && self.marquee.gesture.is_none() && group.is_positive() {
                let (active, angle) = rotation_handle(
                    ui,
                    egui::Id::new(("group-rotation", page)),
                    handles,
                    self.locale,
                );
                if let Some(angle) = angle {
                    self.rotate_objects(page, None, angle);
                    return;
                }
                active
            } else {
                false
            };
        if rotation_active {
            quad_stroke(ui, handles, 1.5);
            return;
        }
        let from_margin = self.marquee.gesture.is_none()
            && ui.input(|i| {
                i.pointer.primary_down()
                    && i.pointer
                        .press_origin()
                        .zip(i.pointer.interact_pos())
                        .is_some_and(|(start, current)| {
                            self.canvas.contains(start)
                                && !sheet.contains(start)
                                && start.y >= sheet.top()
                                && start.y <= sheet.bottom()
                                && start.distance(current) > 6.
                        })
            });
        if (response.drag_started_by(egui::PointerButton::Primary) || from_margin)
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            let corner = (self.marquee.page == page && group.is_positive())
                .then(|| corner_at(handles, start))
                .flatten();
            let start = local(start);
            if let Some(corner) = corner {
                if self.marquee.preview.as_ref().is_none_or(|p| p.committed) {
                    self.mixed_preview(ui.ctx());
                }
                let proportional =
                    self.selected.as_ref().is_none_or(|s| !s.is_image) || self.lock_aspect;
                self.marquee.gesture = Some(Gesture::Resize {
                    start,
                    corner,
                    current: group,
                    proportional,
                });
            } else if self.marquee.page == page
                && group.expand(5. / zoom).contains(start)
                && !self.marquee.selected.is_empty()
            {
                if self.marquee.preview.as_ref().is_none_or(|p| p.committed) {
                    self.mixed_preview(ui.ctx());
                }
                self.marquee.gesture = Some(Gesture::Move {
                    start,
                    delta: Vec2::ZERO,
                });
            } else {
                let add = ui.input(|i| i.modifiers.shift);
                if !add || self.marquee.page != page {
                    self.marquee.clear();
                }
                self.marquee.page = page;
                self.marquee.gesture = Some(Gesture::Box {
                    start,
                    current: start,
                    add,
                });
            }
            if rotated.is_none() {
                self.selected = None;
            }
            self.inline = None;
            self.drawing.selected.clear();
            self.text_selection = None;
            self.close_search();
        }
        if self.marquee.page == page
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
        {
            match &mut self.marquee.gesture {
                Some(Gesture::Box { current, .. }) => *current = local(pos),
                Some(Gesture::Move { start, delta }) => {
                    *delta = local(pos) - *start;
                    ui.ctx().set_cursor_icon(moving_cursor(ui.ctx()));
                }
                Some(Gesture::Resize {
                    start,
                    corner,
                    current,
                    proportional,
                }) => {
                    let delta = local(pos) - *start;
                    *current = rotated.map_or_else(
                        || {
                            canvas::drag_rect(
                                group,
                                DragMode::Corner(*corner),
                                delta,
                                *proportional,
                            )
                        },
                        |frame| oriented_resize(group, frame, *corner, delta),
                    );
                    ui.ctx().set_cursor_icon(resize_cursor(handles, *corner));
                }
                None => {}
            }
        }
        if self.marquee.page == page
            && let Some(preview) = &self.marquee.preview
            && self.marquee.page_texture(page).is_some()
            && let Some(texture) = &preview.layer
        {
            let delta = match self.marquee.gesture {
                Some(Gesture::Move { delta, .. }) => delta,
                _ => preview.offset,
            };
            let resized = match self.marquee.gesture {
                Some(Gesture::Resize { current, .. }) => Some((group, current)),
                _ => preview.resized,
            };
            let image = resized.map_or_else(
                || sheet.translate(delta * zoom),
                |(from, to)| map_rect(sheet, screen(from), screen(to)),
            );
            ui.painter()
                .with_clip_rect(sheet.intersect(ui.clip_rect()))
                .image(
                    texture.id(),
                    image,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                    Color32::WHITE,
                );
        }
        if self.marquee.page == page {
            if let Some(Gesture::Box { start, current, .. }) = self.marquee.gesture {
                let area = screen(Rect::from_two_pos(start, current));
                ui.painter().rect_filled(
                    area,
                    2.,
                    Color32::from_rgba_unmultiplied(60, 125, 255, 25),
                );
                ui.painter().rect_stroke(
                    area,
                    2.,
                    Stroke::new(1.3, icons::ACCENT),
                    StrokeKind::Outside,
                );
            }
            let delta = match self.marquee.gesture {
                Some(Gesture::Move { delta, .. }) => delta,
                _ => Vec2::ZERO,
            };
            let displayed = match self.marquee.gesture {
                Some(Gesture::Resize { current, .. }) => current,
                _ => group.translate(delta),
            };
            if self.marquee.is_moving()
                && self.marquee.page_texture(page).is_none()
                && let Some(frame) = self.raster.frames.get(&page)
            {
                if let Some(quad) = rotated {
                    drag_pixels(
                        ui,
                        frame.texture.id(),
                        sheet,
                        screen(group),
                        screen(displayed),
                        quad.map(screen_point),
                    );
                } else {
                    for item in &self.marquee.selected {
                        drag_pixels(
                            ui,
                            frame.texture.id(),
                            sheet,
                            screen(group),
                            screen(displayed),
                            corners(screen(bounds(item, p))),
                        );
                    }
                }
            }
            for item in self.marquee.selected.iter().filter(|_| rotated.is_none()) {
                let item = bounds(item, p);
                let item = if group.is_positive() {
                    map_rect(item, group, displayed)
                } else {
                    item.translate(delta)
                };
                ui.painter().rect_stroke(
                    screen(item),
                    1.,
                    Stroke::new(0.8, Color32::from_rgba_unmultiplied(60, 125, 255, 120)),
                    StrokeKind::Outside,
                );
            }
            if !self.marquee.selected.is_empty() {
                let r = screen(displayed).expand(3.);
                let handles = rotated.map_or_else(
                    || corners(r),
                    |quad| {
                        let scale = displayed.size() / group.size();
                        quad.map(|point| screen_point(displayed.min + (point - group.min) * scale))
                    },
                );
                quad_stroke(ui, handles, 1.5);
                if group.is_positive() {
                    for point in handles {
                        ui.painter().circle_filled(point, 3., Color32::WHITE);
                        ui.painter()
                            .circle_stroke(point, 3., Stroke::new(1.2, icons::ACCENT));
                    }
                }
                if self.marquee.gesture.is_none()
                    && response.hovered()
                    && let Some(pos) = ui.ctx().pointer_hover_pos()
                {
                    if group.is_positive()
                        && let Some(corner) = corner_at(handles, pos)
                    {
                        ui.ctx().set_cursor_icon(resize_cursor(handles, corner));
                    } else if r.contains(pos) {
                        ui.ctx().set_cursor_icon(moving_cursor(ui.ctx()));
                    }
                }
            }
            if self.marquee.gesture.is_some()
                && (response.drag_stopped() || !ui.input(|i| i.pointer.primary_down()))
            {
                match self.marquee.gesture.take().unwrap() {
                    Gesture::Box {
                        start,
                        current,
                        add,
                    } => {
                        let area = Rect::from_two_pos(start, current).expand(0.5 / zoom);
                        if !add {
                            self.marquee.selected.clear();
                        }
                        let all = inventory.get_or_insert_with(|| self.mixed_inventory(page));
                        for item in all.iter().filter(|i| area.contains_rect(bounds(i, p))) {
                            if !self
                                .marquee
                                .selected
                                .iter()
                                .any(|i| i.target == item.target)
                            {
                                self.marquee.selected.push(item.clone());
                            }
                        }
                        self.finish_mixed_selection(ui.ctx(), page);
                    }
                    Gesture::Resize { current, .. } => {
                        if !self.mixed_resize(p, group, current) {
                            self.marquee.preview = None;
                            self.sync_image_selection(page);
                        }
                    }
                    Gesture::Move { delta, .. } => {
                        if !self.mixed_move(ui.ctx(), delta) {
                            self.marquee.preview = None;
                        }
                    }
                }
            }
        }
        if self.tool == Tool::Select
            && response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let point = local(pos);
            let all = inventory.get_or_insert_with(|| self.mixed_inventory(page));
            // The empty triangles beside a diagonal are not ink. A paint
            // operation may contain several segments, so check all of them.
            use pdfnorris::drawing::{Kind, Target as Stroke};
            let mut misses = std::collections::HashSet::new();
            if let Ok(items) = self.drawing_items(page) {
                let mut hits = std::collections::HashSet::new();
                for item in &items {
                    if let Stroke::Path(id, _) = item.target {
                        if item.drawing.kind != Kind::Line
                            || drawing::hit(item, p, point, 6. / zoom)
                        {
                            hits.insert(id);
                        } else {
                            misses.insert(id);
                        }
                    }
                }
                misses.retain(|id| !hits.contains(id));
            }
            if ui.input(|i| i.modifiers.shift) && self.drawing.page == page {
                for stroke in &self.drawing.selected {
                    if let Stroke::Path(id, _) = stroke.target
                        && let Some(item) = all.iter().find(|i| i.target == MixedTarget::Paint(id))
                        && !self
                            .marquee
                            .selected
                            .iter()
                            .any(|i| i.target == item.target)
                    {
                        self.marquee.selected.push(item.clone());
                    }
                }
            }
            self.drawing.selected.clear();
            let hit = all
                .iter()
                .filter(|i| !matches!(i.target, MixedTarget::Paint(id) if misses.contains(&id)))
                .filter(|i| bounds(i, p).expand(3. / zoom).contains(point))
                .min_by(|a, b| {
                    let priority = |i: &Item| {
                        if matches!(
                            i.target,
                            MixedTarget::Object(pdfcraft_edit::ObjectTarget {
                                kind: ObjectKind::Text,
                                ..
                            })
                        ) {
                            0
                        } else {
                            1
                        }
                    };
                    priority(a)
                        .cmp(&priority(b))
                        .then_with(|| bounds(a, p).area().total_cmp(&bounds(b, p).area()))
                })
                .cloned();
            if !ui.input(|i| i.modifiers.shift) {
                self.marquee.clear();
            }
            self.marquee.page = page;
            if let Some(item) = hit {
                if let Some(index) = self
                    .marquee
                    .selected
                    .iter()
                    .position(|i| i.target == item.target)
                {
                    self.marquee.selected.remove(index);
                } else {
                    self.marquee.selected.push(item);
                }
            }
            self.text_selection = None;
            self.finish_mixed_selection(ui.ctx(), page);
        }
    }
}

// Reuse existing GPU pixels while the isolated layer is being rendered.
// UVs follow the actual four corners, including rotated images.
pub(super) fn drag_pixels(
    ui: &egui::Ui,
    id: egui::TextureId,
    sheet: Rect,
    from: Rect,
    to: Rect,
    quad: [Pos2; 4],
) {
    if !from.is_positive() || !to.is_positive() || !sheet.is_positive() {
        return;
    }
    let mut mesh = egui::Mesh::with_texture(id);
    for point in quad {
        let uv = (point - sheet.min) / sheet.size();
        mesh.vertices.push(egui::epaint::Vertex {
            pos: to.min + (point - from.min) * (to.size() / from.size()),
            uv: Pos2::new(uv.x, uv.y),
            color: Color32::from_white_alpha(226),
        });
    }
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    ui.painter()
        .with_clip_rect(sheet.intersect(ui.clip_rect()))
        .add(egui::Shape::mesh(mesh));
}
impl Preview {
    pub(super) fn textures(&self) -> Option<(egui::TextureId, egui::TextureId)> {
        Some((self.background.as_ref()?.id(), self.layer.as_ref()?.id()))
    }
}

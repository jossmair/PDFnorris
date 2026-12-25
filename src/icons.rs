//! PDFnorris PNG keys and their transparent palette variants.
use eframe::egui::{self, Color32, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Vec2};
#[derive(Clone, Copy, Debug)]
pub enum Icon {
    Brand,
    Open,
    Save,
    Print,
    Select,
    SelectAll,
    Hand,
    AddPdf,
    BlankPage,
    Move,
    Edit,
    Text,
    Image,
    Drawing,
    Line,
    Circle,
    Square,
    Rectangle,
    Table,
    Up,
    Down,
    Highlight,
    Undo,
    Redo,
    Search,
    Previous,
    Next,
    Plus,
    Minus,
    Width,
    Page,
    Delete,
    Close,
    Apply,
    Replace,
    Export,
    Minimize,
    Maximize,
    RotateLeft,
    RotateRight,
    RotationMinus,
    RotationPlus,
    RotationOriginal,
    Bold,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Comment,
    Italic,
    Underline,
    Strike,
    Superscript,
    Subscript,
    AlignJustify,
    Bullets,
    OfficeExport,
    PanelCollapse,
    PanelExpand,
    Fullscreen,
    Globe,
    Thumbnails,
}
pub const INK: Color32 = Color32::from_rgb(30, 49, 73);
pub const ACCENT: Color32 = Color32::from_rgb(226, 101, 15);
pub const RAIL: Color32 = Color32::from_rgb(16, 25, 42);
impl Icon {
    pub fn label(self) -> &'static str {
        match self {
            Self::Brand => "PDFnorris",
            Self::Move => "Déplacer",
            Self::Open => "Ouvrir",
            Self::Save => "Enregistrer",
            Self::Print => "Imprimer",
            Self::Select => "Sélectionner",
            Self::SelectAll => "Tout sélectionner",
            Self::Hand => "Main · déplacer la vue",
            Self::AddPdf => "Ajouter des PDF",
            Self::BlankPage => "Ajouter une page blanche",
            Self::Edit => "Modifier le texte",
            Self::Text => "Ajouter du texte",
            Self::Image => "Insérer une image",
            Self::Drawing => "Dessin",
            Self::Line => "Trait",
            Self::Circle => "Cercle",
            Self::Square => "Carré",
            Self::Rectangle => "Rectangle",
            Self::Table => "Tableau",
            Self::Up => "Haut",
            Self::Down => "Bas",
            Self::Highlight => "Surligner",
            Self::Undo => "Annuler",
            Self::Redo => "Rétablir",
            Self::Search => "Rechercher",
            Self::Previous => "Précédent",
            Self::Next => "Suivant",
            Self::Plus => "Augmenter le zoom",
            Self::Minus => "Réduire le zoom",
            Self::Width => "Adapter à la largeur",
            Self::Page => "Page entière",
            Self::Delete => "Supprimer",
            Self::Close => "Fermer",
            Self::Apply => "Valider",
            Self::Replace => "Remplacer",
            Self::Export => "Enregistrer sous",
            Self::Minimize => "Réduire la fenêtre",
            Self::Maximize => "Agrandir la fenêtre",
            Self::RotateLeft => "Tourner à gauche",
            Self::RotateRight => "Tourner à droite",
            Self::RotationMinus => "Diminuer la rotation de 1°",
            Self::RotationPlus => "Augmenter la rotation de 1°",
            Self::RotationOriginal => "Original",
            Self::Bold => "Gras",
            Self::AlignLeft => "Aligner à gauche",
            Self::AlignCenter => "Centrer",
            Self::AlignRight => "Aligner à droite",
            Self::Comment => "Commentaire",
            Self::Italic => "Italique",
            Self::Underline => "Souligner",
            Self::Strike => "Barrer",
            Self::Superscript => "Exposant",
            Self::Subscript => "Indice",
            Self::AlignJustify => "Justifier",
            Self::Bullets => "Puces",
            Self::OfficeExport => "Exporter en DOCX ou ODT",
            Self::PanelCollapse => "Replier les réglages",
            Self::PanelExpand => "Déplier les réglages",
            Self::Fullscreen => "Lecture plein écran · F11",
            Self::Globe => "Paramètres",
            Self::Thumbnails => "Miniatures",
        }
    }
    fn widget(self, enabled: bool, active: bool, label: &str) -> egui::WidgetInfo {
        use Icon::*;
        if matches!(
            self,
            Select
                | Hand
                | Move
                | Edit
                | Text
                | Image
                | Drawing
                | Line
                | Circle
                | Square
                | Rectangle
                | Table
                | Highlight
                | Comment
                | Width
                | Page
                | Bold
                | Italic
                | Underline
                | Strike
                | Superscript
                | Subscript
                | AlignLeft
                | AlignRight
                | AlignCenter
                | AlignJustify
                | Bullets
                | Thumbnails
        ) {
            egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, active, label)
        } else {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label)
        }
    }
    fn source(self) -> egui::ImageSource<'static> {
        match self {
            Self::Brand => egui::include_image!("../assets/pdfnorris-ui.png"),
            Self::Move => egui::include_image!("../assets/impact/move.png"),
            Self::Open => egui::include_image!("../assets/impact/open.png"),
            Self::Save => egui::include_image!("../assets/impact/save.png"),
            Self::Print => egui::include_image!("../assets/impact/print.png"),
            Self::SelectAll => egui::include_image!("../assets/palette/SelectAll.png"),
            Self::Select => egui::include_image!("../assets/impact/select.png"),
            Self::Hand => egui::include_image!("../assets/impact/hand.png"),
            Self::AddPdf => egui::include_image!("../assets/impact/add-pdf.png"),
            Self::BlankPage => egui::include_image!("../assets/impact/blank-page.png"),
            Self::Edit => egui::include_image!("../assets/impact/edit.png"),
            Self::Text => egui::include_image!("../assets/impact/text.png"),
            Self::Image => egui::include_image!("../assets/impact/image.png"),
            Self::Drawing => egui::include_image!("../assets/impact/drawing.png"),
            Self::Line => egui::include_image!("../assets/impact/line.png"),
            Self::Circle => egui::include_image!("../assets/impact/circle.png"),
            Self::Square => egui::include_image!("../assets/impact/square.png"),
            Self::Rectangle => egui::include_image!("../assets/impact/rectangle.png"),
            Self::Table => egui::include_image!("../assets/impact/table.png"),
            Self::Up => egui::include_image!("../assets/impact/up.png"),
            Self::Down => egui::include_image!("../assets/impact/down.png"),

            Self::Highlight => egui::include_image!("../assets/impact/highlight.png"),
            Self::Undo => egui::include_image!("../assets/impact/undo.png"),
            Self::Redo => egui::include_image!("../assets/impact/redo.png"),
            Self::Search => egui::include_image!("../assets/impact/search.png"),
            Self::Previous => egui::include_image!("../assets/impact/previous.png"),
            Self::Next => egui::include_image!("../assets/impact/next.png"),
            Self::Plus => egui::include_image!("../assets/impact/plus.png"),
            Self::Minus => egui::include_image!("../assets/impact/minus.png"),
            Self::Width => egui::include_image!("../assets/impact/width.png"),
            Self::Page => egui::include_image!("../assets/impact/page.png"),
            Self::Delete => egui::include_image!("../assets/impact/delete.png"),
            Self::Close => egui::include_image!("../assets/impact/close.png"),
            Self::Apply => egui::include_image!("../assets/impact/apply.png"),
            Self::Replace => egui::include_image!("../assets/impact/replace.png"),
            Self::Export => egui::include_image!("../assets/impact/export.png"),
            Self::Minimize => egui::include_image!("../assets/impact/minimize.png"),
            Self::Maximize => egui::include_image!("../assets/impact/maximize.png"),
            Self::RotateLeft => egui::include_image!("../assets/impact/rotateleft.png"),
            Self::RotateRight => egui::include_image!("../assets/impact/rotateright.png"),
            Self::RotationMinus => egui::include_image!("../assets/impact/rotation-minus.png"),
            Self::RotationPlus => egui::include_image!("../assets/impact/rotation-plus.png"),
            Self::RotationOriginal => {
                egui::include_image!("../assets/impact/rotation-original.png")
            }
            Self::Bold => egui::include_image!("../assets/impact/bold.png"),
            Self::AlignLeft => egui::include_image!("../assets/impact/alignleft.png"),
            Self::AlignCenter => egui::include_image!("../assets/impact/aligncenter.png"),
            Self::AlignRight => egui::include_image!("../assets/impact/alignright.png"),
            Self::Comment => egui::include_image!("../assets/impact/comment.png"),
            Self::Italic => egui::include_image!("../assets/impact/italic.png"),
            Self::Underline => egui::include_image!("../assets/impact/underline.png"),
            Self::Strike => egui::include_image!("../assets/impact/strike.png"),
            Self::Superscript => egui::include_image!("../assets/impact/superscript.png"),
            Self::Subscript => egui::include_image!("../assets/impact/subscript.png"),
            Self::AlignJustify => egui::include_image!("../assets/impact/alignjustify.png"),
            Self::Bullets => egui::include_image!("../assets/impact/bullets.png"),
            Self::OfficeExport => egui::include_image!("../assets/impact/office-export.png"),
            Self::PanelCollapse => egui::include_image!("../assets/impact/panel-collapse.png"),
            Self::PanelExpand => egui::include_image!("../assets/impact/panel-expand.png"),
            Self::Fullscreen => egui::include_image!("../assets/impact/fullscreen.png"),
            Self::Globe => egui::include_image!("../assets/impact/globe.png"),
            Self::Thumbnails => egui::include_image!("../assets/impact/thumbnails.png"),
        }
    }
}
/// Resolve the final cursor request to an OS cursor. Use display DPI rather
/// than application or PDF zoom so the hand stays the same physical size.
pub fn apply_hand_cursor(ctx: &egui::Context) {
    use std::sync::OnceLock;
    const SIZES: [u16; 7] = [20, 25, 30, 40, 50, 60, 80];
    static CURSORS: [[OnceLock<Option<egui::CustomCursorImage>>; 7]; 2] =
        [const { [const { OnceLock::new() }; 7] }; 2];

    let held = match ctx.output_mut(|output| output.cursor_icon) {
        egui::CursorIcon::Grab => false,
        egui::CursorIcon::Grabbing => true,
        _ => {
            ctx.set_cursor_image(None);
            return;
        }
    };
    let wanted = 20. * ctx.native_pixels_per_point().unwrap_or(1.);
    let index = SIZES
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (f32::from(**a) - wanted)
                .abs()
                .total_cmp(&(f32::from(**b) - wanted).abs())
        })
        .map_or(0, |(index, _)| index);
    let cursor = CURSORS[usize::from(held)][index].get_or_init(|| {
        let size = SIZES[index];
        let svg = if held {
            include_bytes!("../assets/icons/cursor-hand-closed.svg").as_slice()
        } else {
            include_bytes!("../assets/icons/cursor-hand-open.svg").as_slice()
        };
        let raster = egui_extras::image::load_svg_bytes_with_size(
            svg,
            egui::SizeHint::Width(u32::from(size)),
            &Default::default(),
        )
        .ok()?;
        let rgba = raster
            .pixels
            .iter()
            .flat_map(Color32::to_srgba_unmultiplied)
            .collect();
        let scale = f32::from(size) / 20.;
        Some(egui::CustomCursorImage {
            rgba,
            size: [size; 2],
            // A stable point through the fingers prevents a jump when grabbing.
            hotspot: [(10. * scale).round() as u16, (7. * scale).round() as u16],
        })
    });
    ctx.set_cursor_image(cursor.clone());
}

// Filter the original artwork once at the physical display size. A single
// bilinear sample misses thin strokes when shrinking 96 px to 20–32 px.
fn pixel_rect(rect: Rect, scale: f32) -> Rect {
    // Position subtraction can turn a half pixel into 31.499998 on one axis.
    let size = (rect.size() * scale + Vec2::splat(0.001))
        .round()
        .max(Vec2::splat(1.));
    let min = (rect.center().to_vec2() * scale - size * 0.5).round() / scale;
    Rect::from_min_size(min.to_pos2(), size / scale)
}
pub(crate) fn sampled(
    ctx: &egui::Context,
    source: egui::ImageSource<'static>,
    size: Vec2,
    light: bool,
) -> egui::Image<'static> {
    let egui::ImageSource::Bytes { uri, bytes } = source else {
        return egui::Image::new(source);
    };
    let px = (size * ctx.pixels_per_point() + Vec2::splat(0.001))
        .round()
        .clamp(Vec2::splat(1.), Vec2::splat(512.));
    let (w, h) = (px.x as u32, px.y as u32);
    let key = egui::Id::new(("icon-dpi", uri.as_ref(), light, w, h));
    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key));
    let handle = cached.unwrap_or_else(|| {
        let mut pixels = image::load_from_memory(bytes.as_ref())
            .expect("bundled command PNG")
            .into_rgba8();
        for pixel in pixels.pixels_mut() {
            if light {
                pixel.0 = palette_pixel(pixel.0);
            }
            let alpha = u16::from(pixel[3]);
            for c in &mut pixel.0[..3] {
                *c = ((u16::from(*c) * alpha + 127) / 255) as u8;
            }
        }
        let mut filtered =
            image::imageops::resize(&pixels, w, h, image::imageops::FilterType::Lanczos3);
        for pixel in filtered.pixels_mut() {
            let alpha = pixel[3];
            for c in &mut pixel.0[..3] {
                *c = (*c).min(alpha);
            }
        }
        let image =
            egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], filtered.as_raw());
        let handle = ctx.load_texture(
            format!("{uri}-{w}x{h}"),
            image,
            egui::TextureOptions::LINEAR,
        );
        ctx.data_mut(|d| d.insert_temp(key, handle.clone()));
        handle
    });
    egui::Image::new(&handle).fit_to_exact_size(size)
}
fn paint_icon(p: &egui::Painter, icon: Icon, rect: Rect, light: bool, enabled: bool) {
    let rect = pixel_rect(rect, p.ctx().pixels_per_point());
    let image = sampled(p.ctx(), icon.source(), rect.size(), light);
    if let Ok(egui::load::TexturePoll::Ready { texture }) =
        image.load_for_size(p.ctx(), rect.size())
    {
        p.image(
            texture.id,
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Color32::from_white_alpha(if enabled { 255 } else { 110 }),
        );
    }
}
pub fn draw(p: &egui::Painter, icon: Icon, r: Rect, color: Color32) {
    paint_icon(p, icon, r, false, color != Color32::from_gray(170));
}
// The keycaps are cool blue, the symbols warm orange or ivory. Preserve
// their antialiased edges and map ivory to ink for contrast on light panels.
fn palette_pixel([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let coverage = (f32::from(r) - 48.).clamp(0., 96.) / 96.;
    let warmth = (f32::from(r) - f32::from(b) - 52.).clamp(0., 86.) / 86.;
    let blend =
        |ink: u8, copper: u8| (f32::from(ink) * (1. - warmth) + f32::from(copper) * warmth) as u8;
    [
        blend(30, r.min(223)),
        blend(49, g.min(94)),
        blend(73, 12),
        (coverage * f32::from(a)) as u8,
    ]
}

fn panel_source(icon: Icon) -> Option<egui::ImageSource<'static>> {
    Some(match icon {
        Icon::Select => egui::include_image!("../assets/palette/Select.png"),
        Icon::Line => egui::include_image!("../assets/palette/Line.png"),
        Icon::Circle => egui::include_image!("../assets/palette/Circle.png"),
        Icon::Square => egui::include_image!("../assets/palette/Square.png"),
        Icon::Rectangle => egui::include_image!("../assets/palette/Rectangle.png"),
        Icon::Table => egui::include_image!("../assets/palette/Table.png"),
        Icon::Close => egui::include_image!("../assets/palette/Close.png"),
        Icon::PanelCollapse => egui::include_image!("../assets/palette/PanelCollapse.png"),
        Icon::PanelExpand => egui::include_image!("../assets/palette/PanelExpand.png"),
        Icon::RotationPlus => egui::include_image!("../assets/palette/RotationPlus.png"),
        Icon::RotationMinus => egui::include_image!("../assets/palette/RotationMinus.png"),
        Icon::RotationOriginal => egui::include_image!("../assets/palette/RotationOriginal.png"),
        Icon::Apply => egui::include_image!("../assets/palette/Apply.png"),
        Icon::Delete => egui::include_image!("../assets/palette/Delete.png"),
        Icon::Replace => egui::include_image!("../assets/palette/Replace.png"),
        Icon::Image => egui::include_image!("../assets/palette/Image.png"),
        Icon::Edit => egui::include_image!("../assets/palette/Edit.png"),
        Icon::Move => egui::include_image!("../assets/palette/Move.png"),
        Icon::Previous => egui::include_image!("../assets/palette/Previous.png"),
        Icon::Next => egui::include_image!("../assets/palette/Next.png"),
        Icon::Up => egui::include_image!("../assets/palette/Up.png"),
        Icon::Down => egui::include_image!("../assets/palette/Down.png"),
        Icon::Highlight => egui::include_image!("../assets/palette/Highlight.png"),
        Icon::SelectAll => egui::include_image!("../assets/palette/SelectAll.png"),
        Icon::Bold => egui::include_image!("../assets/palette/Bold.png"),
        Icon::Italic => egui::include_image!("../assets/palette/Italic.png"),
        Icon::Underline => egui::include_image!("../assets/palette/Underline.png"),
        Icon::Strike => egui::include_image!("../assets/palette/Strike.png"),
        Icon::Superscript => egui::include_image!("../assets/palette/Superscript.png"),
        Icon::Subscript => egui::include_image!("../assets/palette/Subscript.png"),
        Icon::AlignLeft => egui::include_image!("../assets/palette/AlignLeft.png"),
        Icon::AlignCenter => egui::include_image!("../assets/palette/AlignCenter.png"),
        Icon::AlignRight => egui::include_image!("../assets/palette/AlignRight.png"),
        Icon::AlignJustify => egui::include_image!("../assets/palette/AlignJustify.png"),
        Icon::Bullets => egui::include_image!("../assets/palette/Bullets.png"),
        Icon::Text => egui::include_image!("../assets/palette/Text.png"),
        _ => return None,
    })
}

fn palette_icon(p: &egui::Ui, icon: Icon, rect: Rect, enabled: bool) {
    let rect = pixel_rect(rect, p.ctx().pixels_per_point());
    sampled(
        p.ctx(),
        panel_source(icon).unwrap_or_else(|| icon.source()),
        rect.size(),
        false,
    )
    .tint(Color32::from_white_alpha(if enabled { 255 } else { 110 }))
    .paint_at(p, rect);
}
fn dialog_icon(p: &egui::Painter, icon: Icon, rect: Rect, enabled: bool) {
    paint_icon(p, icon, rect, true, enabled);
}

pub fn button(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    active: bool,
    enabled: bool,
    size: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::splat(size),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| icon.widget(enabled && ui.is_enabled(), active, label));
    let motion = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(egui::Id::new("animations")))
        .unwrap_or(true);
    let h = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        enabled && response.hovered(),
        if motion { 0.14 } else { 0. },
    );
    let face = rect.shrink(2.);
    if matches!(
        icon,
        Icon::PanelCollapse
            | Icon::PanelExpand
            | Icon::RotationMinus
            | Icon::RotationPlus
            | Icon::RotationOriginal
    ) {
        palette_icon(ui, icon, face, enabled);
    } else {
        draw(
            ui.painter(),
            icon,
            face,
            if enabled {
                INK
            } else {
                Color32::from_gray(170)
            },
        );
    }
    // Draw the outline last and keep the entire stroke within the hit target.
    if active || h > 0. || response.has_focus() {
        let color = if response.has_focus() {
            Color32::from_rgb(255, 194, 125)
        } else if active {
            ACCENT
        } else {
            Color32::from_rgb(255, 184, 110)
        };
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            size * 0.18,
            Stroke::new(
                if active || response.has_focus() {
                    2.
                } else {
                    h
                },
                color,
            ),
            StrokeKind::Inside,
        );
    }
    response
}
pub fn chip(ui: &mut egui::Ui, icon: Icon, label: &str, active: bool) -> Response {
    chip_on(ui, icon, label, active, Surface::Panel)
}
pub fn title_key(ui: &mut egui::Ui, icon: Icon, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(30., 32.), Sense::click());
    response.widget_info(|| icon.widget(ui.is_enabled(), false, label));
    let motion = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(egui::Id::new("animations")))
        .unwrap_or(true);
    let pressed = response.is_pointer_button_down_on();
    let hot = ui.is_enabled() && (response.hovered() || pressed);
    let t = ui.ctx().animate_bool_with_time(
        response.id.with("title-hover"),
        hot,
        if motion { 0.11 } else { 0. },
    );
    let accent = if matches!(icon, Icon::Close) {
        Color32::from_rgb(255, 83, 67)
    } else {
        Color32::from_rgb(255, 159, 48)
    };
    let side = if pressed { 24. } else { 25. + 2. * t };
    let face = Rect::from_center_size(rect.center(), Vec2::splat(side));
    let painter = ui.painter();
    if t > 0. {
        painter.rect_filled(face.expand(1.5), 7., accent.gamma_multiply(0.32 * t));
    }
    let face = pixel_rect(face, ui.ctx().pixels_per_point());
    sampled(ui.ctx(), icon.source(), face.size(), false)
        .corner_radius(5.)
        .paint_at(ui, face);
    if t > 0. {
        let light = if matches!(icon, Icon::Close) {
            accent
        } else {
            Color32::from_rgb(255, 196, 100)
        };
        painter.rect_filled(
            face,
            5.,
            light.gamma_multiply(t * if pressed { 0.32 } else { 0.16 }),
        );
        painter.rect_stroke(
            face,
            5.,
            Stroke::new(1.5, accent.gamma_multiply(t)),
            StrokeKind::Inside,
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.shrink(0.5),
            7.,
            Stroke::new(1.5, Color32::WHITE),
            StrokeKind::Inside,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
enum Surface {
    Panel,
    Dialog,
}
pub fn dialog_close(ui: &mut egui::Ui) -> Response {
    chip_on(ui, Icon::Close, "", false, Surface::Dialog)
}
fn chip_on(ui: &mut egui::Ui, icon: Icon, label: &str, active: bool, surface: Surface) -> Response {
    let enabled = ui.is_enabled();
    let text_width = if label.is_empty() {
        0.
    } else {
        ui.fonts_mut(|f| {
            f.layout_no_wrap(label.into(), egui::FontId::proportional(13.), INK)
                .size()
                .x
                + 8.
        })
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(30. + text_width, 32.), Sense::click());
    let accessible = if label.is_empty() {
        crate::ui::i18n::Locale::for_context(ui.ctx()).text(icon.label())
    } else {
        label
    };
    response.widget_info(|| icon.widget(enabled, active, accessible));
    if enabled && (active || response.hovered() || response.has_focus()) {
        ui.painter().rect_filled(
            rect,
            8.,
            if active {
                Color32::from_rgb(255, 226, 197)
            } else {
                Color32::from_rgba_unmultiplied(239, 132, 49, 28)
            },
        );
    }
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect, 8., Stroke::new(1., ACCENT), StrokeKind::Inside);
    }
    let key_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 15., rect.center().y),
        Vec2::splat(25.),
    );
    match surface {
        Surface::Panel => palette_icon(ui, icon, key_rect, enabled),
        Surface::Dialog => dialog_icon(ui.painter(), icon, key_rect, enabled),
    }
    if !label.is_empty() {
        ui.painter().text(
            Pos2::new(rect.left() + 30., rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.),
            INK,
        );
    }
    response
}
pub fn small(ui: &mut egui::Ui, icon: Icon, label: &str) -> Response {
    chip(ui, icon, label, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_pictogram_renders_at_high_resolution() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        for icon in [
            Icon::Brand,
            Icon::Move,
            Icon::Open,
            Icon::Save,
            Icon::Print,
            Icon::Select,
            Icon::Hand,
            Icon::AddPdf,
            Icon::BlankPage,
            Icon::Edit,
            Icon::Text,
            Icon::Image,
            Icon::Drawing,
            Icon::Line,
            Icon::Circle,
            Icon::Square,
            Icon::Rectangle,
            Icon::Table,
            Icon::Up,
            Icon::Down,
            Icon::Highlight,
            Icon::Undo,
            Icon::Redo,
            Icon::Search,
            Icon::Previous,
            Icon::Next,
            Icon::Plus,
            Icon::Minus,
            Icon::Width,
            Icon::Page,
            Icon::Delete,
            Icon::Close,
            Icon::Apply,
            Icon::Replace,
            Icon::Export,
            Icon::Minimize,
            Icon::Maximize,
            Icon::RotateLeft,
            Icon::RotateRight,
            Icon::RotationMinus,
            Icon::RotationPlus,
            Icon::RotationOriginal,
            Icon::Bold,
            Icon::AlignLeft,
            Icon::AlignCenter,
            Icon::AlignRight,
            Icon::Comment,
            Icon::Italic,
            Icon::Underline,
            Icon::Strike,
            Icon::Superscript,
            Icon::Subscript,
            Icon::AlignJustify,
            Icon::Bullets,
            Icon::OfficeExport,
            Icon::PanelCollapse,
            Icon::PanelExpand,
            Icon::Fullscreen,
            Icon::Globe,
            Icon::Thumbnails,
        ] {
            // PNG decoding is asynchronous. Wait only for pending textures.
            let image = egui::Image::new(icon.source()).fit_to_exact_size(Vec2::splat(96.));
            let start = std::time::Instant::now();
            let texture = loop {
                match image.load_for_size(&ctx, Vec2::splat(96.)) {
                    Ok(egui::load::TexturePoll::Ready { texture }) => break texture,
                    Ok(egui::load::TexturePoll::Pending { .. })
                        if start.elapsed().as_secs() < 5 =>
                    {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(error) => panic!("Icon {icon:?} failed to load: {error}"),
                    Ok(_) => panic!("Icon {icon:?} timed out"),
                }
            };
            let manager = ctx.tex_manager();
            assert_eq!(manager.read().meta(texture.id).unwrap().size, [96, 96]);
        }
    }
}

#[cfg(test)]
#[test]
fn horizontal_controls_keep_visible_pixels_with_relief_effects() {
    for bytes in [
        include_bytes!("../assets/impact/minimize.png").as_slice(),
        include_bytes!("../assets/impact/minus.png").as_slice(),
    ] {
        let pixels = image::load_from_memory(bytes)
            .unwrap()
            .thumbnail(24, 24)
            .to_rgb8();
        assert!(pixels.pixels().filter(|p| p[0] > 170 && p[1] > 60).count() > 15);
    }
}

#[test]
fn palette_removes_blue_keycaps_and_keeps_contrast() {
    assert_eq!(palette_pixel([34, 44, 58, 255])[3], 0);
    assert_eq!(palette_pixel([246, 232, 210, 255]), [30, 49, 73, 255]);
    assert_eq!(palette_pixel([255, 124, 10, 255]), [223, 94, 12, 255]);
}

#[test]
fn panel_art_has_clear_edges_and_visible_centres() {
    for icon in [
        Icon::Select,
        Icon::Line,
        Icon::Circle,
        Icon::Square,
        Icon::Rectangle,
        Icon::Table,
        Icon::Close,
        Icon::PanelCollapse,
        Icon::PanelExpand,
        Icon::RotationPlus,
        Icon::RotationMinus,
        Icon::RotationOriginal,
        Icon::Apply,
        Icon::Delete,
        Icon::Replace,
        Icon::Image,
        Icon::Edit,
        Icon::Move,
        Icon::Previous,
        Icon::Next,
        Icon::Up,
        Icon::Down,
        Icon::Highlight,
        Icon::SelectAll,
        Icon::Bold,
        Icon::Italic,
        Icon::Underline,
        Icon::Strike,
        Icon::Superscript,
        Icon::Subscript,
        Icon::AlignLeft,
        Icon::AlignCenter,
        Icon::AlignRight,
        Icon::AlignJustify,
        Icon::Bullets,
        Icon::Text,
    ] {
        let egui::ImageSource::Bytes { bytes, .. } = panel_source(icon).unwrap() else {
            panic!()
        };
        let pixels = image::load_from_memory(bytes.as_ref())
            .unwrap()
            .into_rgba8();
        assert_eq!(pixels.dimensions(), (96, 96));
        assert!(
            pixels
                .enumerate_pixels()
                .all(|(x, y, p)| (x > 0 && y > 0 && x < 95 && y < 95) || p[3] == 0),
            "{icon:?} edge"
        );
        assert!(
            pixels.pixels().filter(|p| p[3] > 160).count() > 200,
            "{icon:?}"
        );
    }
}

#[test]
fn command_textures_match_physical_pixels_and_reuse_cache() {
    let ctx = egui::Context::default();
    for dpi in [1., 1.25, 1.5, 2.] {
        ctx.set_pixels_per_point(dpi);
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let scale = ui.ctx().pixels_per_point();
            assert_eq!(scale, dpi);
            for side in [21., 25., 32.] {
                let rect = pixel_rect(
                    Rect::from_center_size(Pos2::new(42.3, 25.6), Vec2::splat(side)),
                    scale,
                );
                assert!(
                    (rect.min.to_vec2() * scale - (rect.min.to_vec2() * scale).round()).length()
                        < 0.001
                );
                let texture = || {
                    let image = sampled(&ctx, Icon::Open.source(), rect.size(), false);
                    let Ok(egui::load::TexturePoll::Ready { texture }) =
                        image.load_for_size(&ctx, rect.size())
                    else {
                        panic!()
                    };
                    texture.id
                };
                let id = texture();
                assert_eq!(texture(), id);
                assert_eq!(
                    ctx.tex_manager().read().meta(id).unwrap().size,
                    [(side * dpi).round() as usize; 2]
                );
            }
        });
        output.textures_delta.clear();
    }
}

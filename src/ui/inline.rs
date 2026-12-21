//! Inline layout adapted from PdfCraft 0.9 edit_text_ui.rs (MIT OR Apache-2.0).
//! Source glyphs are removed on a disposable COS clone; the real page background is retained.
use super::{Selection, Target, raster::Background};
use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rect, Vec2};
use pdfcraft_edit::{TextBlock, TextLine};
use pdfcraft_render::PageInfo;
use std::{collections::HashMap, sync::Arc};

pub struct Inline {
    pub selection: Selection,
    pub original: String,
    pub source: Option<TextBlock>,
    pub lines: Vec<TextLine>,
    pub background: Background,
    pub fonts: HashMap<String, String>,
    pub focus: bool,
    pub(super) cursor: Option<egui::text::CCursorRange>,
    pub committed: bool,
    #[cfg(test)]
    pub(super) preview_rows: Vec<Pos2>,
    #[cfg(test)]
    pub(super) preview_characters: Vec<Vec<(char, Pos2)>>,
    leading_spaces: std::collections::HashMap<usize, f64>,
    last_layout: Option<Arc<egui::Galley>>,
    pub view: PageInfo,
    pub screen: Rect,
    pub(super) displayed_frame: Option<Vec2>,
    pub reflow: bool,
    pub(super) initial_pointer: Option<Vec2>,
    pub(super) grouping_revision: u8,
}
// The editor inserts a space for a PDF tab stop. Subtract the actual
// widths of the marker and that space before adding the remaining gap.
#[derive(Default)]
struct BulletIndent(Option<(f64, f32)>);

impl BulletIndent {
    fn gap(
        &mut self,
        ui: &egui::Ui,
        line: &TextLine,
        part: &str,
        font: &egui::FontId,
        scale: f32,
        spacing: f32,
    ) -> f32 {
        let measure = |text: &str| {
            ui.fonts_mut(|f| {
                f.layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::BLACK)
                    .size()
                    .x
            })
        };
        let previous = self.0.take();
        if line.is_list_marker() {
            self.0 = Some((
                line.rect[0],
                measure(part.rsplit('\n').next().unwrap_or_default()),
            ));
            return 0.;
        }
        let Some((start, marker)) = previous else {
            return 0.;
        };
        if part.starts_with('\n') {
            return 0.;
        }
        let whitespace = &part[..part.len() - part.trim_start().len()];
        ((line.rect[0] - start) as f32 * scale
            - marker
            - measure(whitespace)
            - spacing * (whitespace.chars().count() + 1) as f32)
            .max(0.)
    }
}

impl Inline {
    fn turned_angle(&self) -> Option<f32> {
        let angle = f64::from(self.view.rotation) - self.source.as_ref()?.rotation;
        let angle = (angle + 180.).rem_euclid(360.) - 180.;
        (angle.abs() > 0.1).then(|| angle.to_radians() as f32)
    }

    pub fn new(
        ctx: &egui::Context,
        editor: &pdfnorris::document::Editor,
        selection: Selection,
        scale: f32,
    ) -> Result<Self, String> {
        let page = selection.page;
        let source = match selection.target {
            Target::Block(i) => editor.blocks(page)?.get(i).cloned(),
            _ => None,
        };
        let lines = pdfcraft_edit::text_lines(&editor.doc, page).map_err(|e| e.to_string())?;
        // Cache PDF metrics outside the per-keystroke layout path.
        let leading_spaces = source
            .iter()
            .flat_map(|block| block.lines.iter().copied())
            .take(128)
            .filter_map(|index| {
                Some((
                    index,
                    lines.get(index)?.edited_space_width(&editor.doc, page)?,
                ))
            })
            .collect();
        let bytes = editor.preview_without(
            page,
            match selection.target {
                Target::Block(i) => Some(i),
                _ => None,
            },
            match selection.target {
                Target::Added(i) => Some(i),
                _ => None,
            },
        )?;
        let mut definitions = ctx.fonts(|f| f.definitions().clone());
        let prefix = format!("document-{}-", editor.instance);
        definitions
            .font_data
            .retain(|name, _| !name.starts_with(&prefix));
        definitions.families.retain(
            |family, _| !matches!(family,FontFamily::Name(name)if name.starts_with(&prefix)),
        );
        let programs =
            pdfcraft_edit::text::text_editor_fonts(&editor.doc, page).map_err(|e| e.to_string())?;
        let mut fonts = HashMap::new();
        for (i, p) in programs.iter().enumerate() {
            let name = format!("{prefix}{i}");
            definitions.font_data.insert(
                name.clone(),
                Arc::new(egui::FontData::from_owned(p.bytes.clone())),
            );
            fonts.insert(p.resource.clone(), name);
        }
        for p in &programs {
            if let Some(name) = fonts.get(&p.resource) {
                let mut stack = vec![name.clone()];
                stack.extend(
                    programs
                        .iter()
                        .filter(|f| f.face == p.face && f.resource != p.resource)
                        .filter_map(|f| fonts.get(&f.resource).cloned()),
                );
                if let Some(fallback) = definitions.families.get(&FontFamily::Proportional) {
                    stack.extend(fallback.iter().cloned());
                }
                definitions
                    .families
                    .insert(FontFamily::Name(name.clone().into()), stack);
            }
        }
        if !fonts.is_empty() {
            ctx.set_fonts(definitions);
        }
        Ok(Self {
            original: selection.draft.clone(),
            selection,
            source,
            lines,
            background: Background::new(bytes, page, scale),
            fonts,
            focus: true,
            cursor: None,
            committed: false,
            #[cfg(test)]
            preview_rows: Vec::new(),
            #[cfg(test)]
            preview_characters: Vec::new(),
            leading_spaces,
            last_layout: None,
            view: editor
                .info
                .pages
                .get(page)
                .cloned()
                .ok_or("Page introuvable.")?,
            screen: Rect::NOTHING,
            displayed_frame: None,
            reflow: false,
            initial_pointer: None,
            grouping_revision: editor.text_grouping_revision(),
        })
    }
    /// Only for an empty frame drawn by the text tool. A nearby line must be
    /// in the same column, visible, horizontal and usable as ordinary text.
    pub(super) fn match_nearby_text(&mut self, editor: &pdfnorris::document::Editor) {
        let s = &mut self.selection;
        if s.target != Target::New
            || !s.draft.is_empty()
            || self.view.rotation != 0
            || s.typing != Default::default()
        {
            return;
        }
        let [left, _, _, top] = s.data(&self.view).rect;
        let Ok(blocks) = editor.blocks(s.page) else {
            return;
        };
        let nearest = blocks
            .iter()
            .filter(|b| !b.invisible && b.rotation.abs() < 0.1)
            .flat_map(|b| &b.lines)
            .filter_map(|i| self.lines.get(*i))
            .filter(|l| {
                l.decodable
                    && (5.0..=48.).contains(&l.size)
                    && l.text.chars().filter(|c| c.is_alphabetic()).take(3).count() == 3
                    && l.color.iter().any(|c| *c < 0.8)
                    && left >= l.rect[0] - l.size
                    && left <= l.rect[2] + l.size
                    && (l.rect[3] - top).abs() <= 2.5 * l.size
            })
            .min_by(|a, b| (a.rect[3] - top).abs().total_cmp(&(b.rect[3] - top).abs()));
        let Some(line) = nearest else { return };
        s.original_size = line.size;
        s.size = line.size;
        s.color = line.color.map(|v| v as f32);
        s.original_color = s.color;
        s.original_bold = line.bold;
        s.bold = line.bold;
        s.italic = line.italic;
        s.font_name = line.base_font.rsplit('+').next().unwrap_or_default().into();
        s.typing = pdfnorris::rich::Format {
            resource: Some(line.font.clone()),
            font_name: Some(s.font_name.clone()),
            size: Some(line.size),
            color: Some(line.color),
            bold: Some(line.bold),
            italic: Some(line.italic),
            ..Default::default()
        };
    }

    pub fn changed(&self) -> bool {
        self.selection.draft != self.original
            || self.selection.style_changed()
            || (matches!(self.selection.target, Target::New) && !self.selection.draft.is_empty())
    }
    fn fonts_ready(&self, ctx: &egui::Context) -> bool {
        let ready = ctx.fonts(|f| {
            let definitions = f.definitions();
            self.fonts.values().all(|name| {
                definitions
                    .families
                    .get(&FontFamily::Name(name.clone().into()))
                    .is_some_and(|stack| {
                        !stack.is_empty()
                            && stack
                                .iter()
                                .all(|font| definitions.font_data.contains_key(font))
                    })
            })
        });
        if !ready {
            ctx.request_repaint();
        }
        ready
    }
    /// set_fonts takes effect at the next frame. Drag previews can be created
    /// immediately after committing a new face, before that family is bound.
    pub fn layout(
        &self,
        ui: &egui::Ui,
        text: &str,
        zoom: f32,
        width: f32,
    ) -> Option<Arc<egui::Galley>> {
        (self.turned_angle().is_none() && self.fonts_ready(ui.ctx()))
            .then(|| self.layout_ready(ui, text, zoom, width))
    }
    /// Reflow only a source line which grew into an existing continuation.
    /// Substituting a single ASCII space keeps every caret and style byte offset.
    pub(super) fn flowing_text<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        use std::borrow::Cow;
        let Some(block) = &self.source else {
            return Cow::Borrowed(text);
        };
        if text == self.original
            || self.reflow
            || block.rows.len() < 2
            || block.rotation.abs() > 0.1
            || self.original != block.editor_text
            || text.split('\n').count() != block.rows.len()
        {
            return Cow::Borrowed(text);
        }
        let mut result = Cow::Borrowed(text);
        let mut offset = 0;
        let mut edited = text.split('\n').peekable();
        for (pair, old) in block.rows.windows(2).zip(self.original.split('\n')) {
            let Some(current) = edited.next() else { break };
            offset += current.len() + 1;
            let ([a], [b]) = (pair[0].as_slice(), pair[1].as_slice()) else {
                continue;
            };
            let (Some(a), Some(b)) = (self.lines.get(*a), self.lines.get(*b)) else {
                continue;
            };
            let Some(next) = edited.peek() else { break };
            let gap = a.baseline()[1] - b.baseline()[1];
            if current.chars().count() > old.chars().count()
                && old.split_whitespace().count() >= 4
                && current.ends_with(|c: char| c.is_alphabetic())
                && next.starts_with(char::is_lowercase)
                && *next == b.text
                && old == a.text
                && a.font == b.font
                && (a.size - b.size).abs() < 0.01
                && (a.rect[0] - b.rect[0]).abs() < 1.
                && (a.rect[2] - block.rect[2]).abs() < a.size * 2.
                && gap > 0.
                && gap < 1.6 * a.size
            {
                result.to_mut().replace_range(offset - 1..offset, " ");
            }
        }
        result
    }
    // Keep soft wraps out of the editable buffer and its cursor offsets.
    // Only freeze the last displayed layout for a matching native draft.
    pub(super) fn displayed_lines(&self, text: &str) -> Option<String> {
        let s = &self.selection;
        let galley = self.last_layout.as_ref()?;
        if self.source.is_none() || self.reflow || s.draft == self.original {
            return None;
        }
        Self::layout_lines(galley, text)
    }

    pub(super) fn layout_lines(galley: &egui::Galley, text: &str) -> Option<String> {
        if galley.text() != text {
            return None;
        }
        // A turned paragraph already uses its local writing axis in the
        // galley. No soft breaks means the draft is the exact row plan,
        // even for shaped glyphs without a 1:1 character mapping.
        if galley.rows.len() == text.split('\n').count()
            && galley
                .rows
                .iter()
                .take(galley.rows.len().saturating_sub(1))
                .all(|r| r.ends_with_newline)
        {
            return Some(text.to_owned());
        }
        let mut lines = String::with_capacity(text.len());
        let mut offset = 0;
        for row in &galley.rows {
            let end = offset + row.text().len();
            let part = text.get(offset..end)?;
            lines.push_str(part);
            offset = end;
            if row.ends_with_newline {
                if text.as_bytes().get(offset) != Some(&b'\n') {
                    return None;
                }
                lines.push('\n');
                offset += 1;
            } else if offset < text.len() {
                // Never introduce a hard break within a word or a URL.
                if !part.ends_with(' ') {
                    return None;
                }
                lines.pop();
                lines.push('\n');
            }
        }
        (offset == text.len()).then_some(lines)
    }

    fn layout_ready(&self, ui: &egui::Ui, text: &str, zoom: f32, width: f32) -> Arc<egui::Galley> {
        let flowing = self.flowing_text(text);
        let text = flowing.as_ref();
        let s = &self.selection;
        if self.turned_angle().is_some()
            || (self.view.rotation != 0 && self.source.is_some())
            || self.reflow
            || !s.rich.is_empty()
            || s.typing != Default::default()
            || s.line_spacing.is_some()
        {
            return self.formatted_layout(ui, text, zoom, width);
        }
        let color = |c: [f64; 3]| {
            Color32::from_rgb(
                (c[0].clamp(0.0, 1.0) * 255.0) as u8,
                (c[1].clamp(0.0, 1.0) * 255.0) as u8,
                (c[2].clamp(0.0, 1.0) * 255.0) as u8,
            )
        };
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = if text == self.original && !s.style_changed() {
            f32::INFINITY
        } else {
            width
        };
        let font_for = |resource: &str, size: f64, bold: bool| {
            let family = s
                .resource
                .as_deref()
                .and_then(|r| self.fonts.get(r))
                .or_else(|| {
                    if s.family.is_none() && s.bold == s.original_bold {
                        self.fonts.get(resource)
                    } else {
                        None
                    }
                })
                .map(|n| FontFamily::Name(n.clone().into()))
                .unwrap_or_else(|| match s.family {
                    Some(pdfcraft_edit::Family::Courier) => FontFamily::Monospace,
                    _ => FontFamily::Name(if bold { "Interface-Bold" } else { "Interface" }.into()),
                });
            FontId::new((size as f32 * zoom).clamp(1.0, 300.0), family)
        };
        let spans = self
            .source
            .as_ref()
            .map(|block| block.edited_spans(text))
            .unwrap_or_default();
        if self.source.is_some() {
            let mut indent = BulletIndent::default();
            for (range, index) in &spans {
                if let Some(line) = self.lines.get(*index) {
                    let size = if s.size != s.original_size {
                        s.size
                    } else {
                        line.size
                    };
                    let bold = if s.bold != s.original_bold {
                        s.bold
                    } else {
                        line.bold
                    };
                    let font = font_for(&line.font, size, bold);
                    let natural = ui.fonts_mut(|f| {
                        f.layout_no_wrap(line.text.clone(), font.clone(), Color32::BLACK)
                            .size()
                            .x
                    });
                    let target =
                        ((line.rect[2] - line.rect[0]) * size / line.size.max(0.01)) as f32 * zoom;
                    let spacing =
                        if !line.is_list_marker() && s.family.is_none() && s.resource.is_none() {
                            (target - natural)
                                / line.text.chars().count().saturating_sub(1).max(1) as f32
                        } else {
                            0.0
                        };
                    let part = text.get(range.clone()).unwrap_or_default();
                    let gap = indent.gap(ui, line, part, &font, zoom, spacing);
                    job.append(
                        part,
                        gap,
                        egui::TextFormat {
                            font_id: font,
                            color: color(if s.color != s.original_color {
                                s.color.map(f64::from)
                            } else {
                                line.color
                            }),
                            extra_letter_spacing: spacing,
                            italics: line.italic && !self.fonts.contains_key(&line.font),
                            ..Default::default()
                        },
                    );
                }
            }
        } else {
            job.append(
                text,
                0.0,
                egui::TextFormat {
                    font_id: font_for("", s.size, s.bold),
                    color: color(s.color.map(f64::from)),
                    ..Default::default()
                },
            );
        }
        let mut galley = ui.fonts_mut(|f| f.layout_job(job));
        if self.view.rotation != 0 {
            return galley;
        }
        let Some(block) = &self.source else {
            return galley;
        };
        let mut sources: Vec<(f64, [f64; 4])> = Vec::new();
        for (index, row) in block.rows.iter().enumerate() {
            let geometry = || {
                let first = row.first().and_then(|i| self.lines.get(*i))?;
                let rect = row
                    .iter()
                    .filter_map(|i| self.lines.get(*i))
                    .map(|l| l.rect)
                    .reduce(|a, b| {
                        [
                            a[0].min(b[0]),
                            a[1].min(b[1]),
                            a[2].max(b[2]),
                            a[3].max(b[3]),
                        ]
                    })?;
                Some((first.baseline()[1], rect))
            };
            let Some((base, rect)) = geometry() else {
                continue;
            };
            // Empty lines have no PDF glyphs. Keep their row indices and
            // interpolate the caret positions between the two real baselines.
            if let Some((prev, bounds)) = sources.last().copied() {
                let missing = index.saturating_sub(sources.len());
                for n in 1..=missing {
                    let dy = (base - prev) * n as f64 / (missing + 1) as f64;
                    sources.push((
                        prev + dy,
                        [bounds[0], bounds[1] + dy, bounds[2], bounds[3] + dy],
                    ));
                }
            }
            sources.push((base, rect));
        }
        let Some((first_baseline, _)) = sources.first().copied() else {
            return galley;
        };
        let leading = sources
            .windows(2)
            .map(|r| (r[0].0 - r[1].0).abs())
            .rfind(|v| *v > 0.0)
            .unwrap_or_else(|| {
                block
                    .lines
                    .first()
                    .and_then(|index| self.lines.get(*index))
                    .map_or(block.size * 1.2, TextLine::wrap_leading)
            });
        let unit =
            self.view.height as f64 / (self.view.crop[3] - self.view.crop[1]).max(0.001) as f64;
        let scale = zoom * unit as f32;
        let g = Arc::make_mut(&mut galley);
        let mut bounds = Rect::NOTHING;
        let mut meshes = Rect::NOTHING;
        let mut row_byte = 0;
        for (index, placed) in g.rows.iter_mut().enumerate() {
            let (last_base, last_rect) = sources
                .last()
                .copied()
                .unwrap_or((first_baseline, block.rect));
            let (base, r) = sources.get(index).copied().unwrap_or((
                last_base - index.saturating_add(1).saturating_sub(sources.len()) as f64 * leading,
                last_rect,
            ));
            let ratio = if s.size != s.original_size {
                s.size / s.original_size.max(0.01)
            } else {
                1.0
            };
            let ascent =
                ((r[3] - sources.get(index).map_or(last_base, |s| s.0)) * ratio) as f32 * scale;
            let descent =
                ((sources.get(index).map_or(last_base, |s| s.0) - r[1]) * ratio) as f32 * scale;
            let ends_with_newline = placed.ends_with_newline;
            let row = Arc::make_mut(&mut placed.row);
            placed.pos.y = (block.rect[3] - base) as f32 * scale - ascent;
            // The ink box may protrude to the left of the text origin.
            let start = block
                .rows
                .get(index)
                .or_else(|| block.rows.last())
                .and_then(|row| row.first())
                .and_then(|id| self.lines.get(*id))
                .map_or(r[0], |line| line.baseline()[0]);
            placed.pos.x = (start - block.rect[0]) as f32 * scale;
            if text != self.original
                && !s.style_changed()
                && let Some((count, glyph)) = row
                    .glyphs
                    .iter()
                    .enumerate()
                    .find(|(_, g)| !matches!(g.chr, ' ' | '\u{a0}'))
                && count > 0
                && !glyph.chr.is_whitespace()
            {
                let span_index = spans.partition_point(|(range, _)| range.end <= row_byte);
                if let Some(space) = spans
                    .get(span_index)
                    .and_then(|(_, run)| self.leading_spaces.get(run))
                {
                    placed.pos.x += *space as f32 * scale * count as f32 - glyph.pos.x;
                }
            }
            row_byte += row
                .glyphs
                .iter()
                .map(|glyph| glyph.chr.len_utf8())
                .sum::<usize>()
                + usize::from(ends_with_newline);
            for glyph in &mut row.glyphs {
                let dy = ascent - glyph.pos.y;
                glyph.pos.y = ascent;
                glyph.font_ascent = ascent;
                glyph.font_height = ascent + descent;
                glyph.line_height = ascent + descent;
                if !glyph.uv_rect.is_nothing() {
                    for vertex in row
                        .visuals
                        .mesh
                        .vertices
                        .iter_mut()
                        .skip(glyph.first_vertex as usize)
                        .take(4)
                    {
                        vertex.pos.y += dy;
                    }
                }
            }
            row.size.y = (ascent + descent).max(1.0);
            row.visuals.mesh_bounds = row
                .visuals
                .mesh
                .vertices
                .iter()
                .fold(Rect::NOTHING, |r, v| {
                    r.union(Rect::from_min_max(v.pos, v.pos))
                });
            bounds = bounds.union(Rect::from_min_size(placed.pos, row.size));
            meshes = meshes.union(row.visuals.mesh_bounds.translate(placed.pos.to_vec2()));
        }
        g.rect = Rect::from_min_max(
            Pos2::ZERO,
            egui::pos2(bounds.right().max(0.0), bounds.bottom().max(0.0)),
        );
        g.mesh_bounds = meshes;
        galley
    }
    fn formatted_layout(
        &self,
        ui: &egui::Ui,
        text: &str,
        zoom: f32,
        width: f32,
    ) -> Arc<egui::Galley> {
        let s = &self.selection;
        let unit = if self.view.rotation.is_multiple_of(180) {
            self.view.width
        } else {
            self.view.height
        } / (self.view.crop[2] - self.view.crop[0]).max(0.001);
        let source = self
            .source
            .as_ref()
            .map(|b| b.edited_spans(text))
            .unwrap_or_default();
        let mut edges = vec![0, text.len()];
        for (r, _) in &source {
            edges.extend([r.start, r.end]);
        }
        for span in &s.rich {
            edges.extend([
                span.range.start.min(text.len()),
                span.range.end.min(text.len()),
            ]);
        }
        edges.sort_unstable();
        edges.dedup();
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = width;
        let mut indent = BulletIndent::default();
        for edge in edges.windows(2) {
            let (start, end) = (edge[0], edge[1]);
            let Some(part) = text.get(start..end) else {
                continue;
            };
            let line = source
                .iter()
                .find(|(r, _)| r.contains(&start))
                .and_then(|(_, i)| self.lines.get(*i));
            let format = s
                .rich
                .iter()
                .find(|r| r.range.contains(&start))
                .map(|r| r.format.clone())
                .unwrap_or_else(|| {
                    if s.draft.is_empty() {
                        s.typing.clone()
                    } else {
                        Default::default()
                    }
                });
            let size = format
                .size
                .unwrap_or_else(|| line.map_or(s.size, |l| l.size));
            let rgb = format
                .color
                .unwrap_or_else(|| line.map_or(s.color.map(f64::from), |l| l.color));
            let color = Color32::from_rgb(
                (rgb[0] * 255.) as u8,
                (rgb[1] * 255.) as u8,
                (rgb[2] * 255.) as u8,
            );
            let bold = format
                .bold
                .unwrap_or_else(|| line.map_or(s.bold, |l| l.bold));
            let italic = format
                .italic
                .unwrap_or_else(|| line.map_or(s.italic, |l| l.italic));
            let key = format
                .resource
                .as_deref()
                .or(s.resource.as_deref())
                .or_else(|| line.map(|l| l.font.as_str()));
            let embedded = key.and_then(|r| self.fonts.get(r));
            let family = embedded
                .map(|n| FontFamily::Name(n.clone().into()))
                .unwrap_or_else(|| {
                    FontFamily::Name(if bold { "Interface-Bold" } else { "Interface" }.into())
                });
            let script = format.script.unwrap_or(0);
            let font = FontId::new(
                (size as f32 * zoom * unit * if script == 0 { 1. } else { 0.7 }).clamp(1., 400.),
                family,
            );
            let spacing = if format.resource.is_none() && format.family.is_none() {
                line.filter(|l| !l.is_list_marker()).map_or(0., |l| {
                    let natural = ui.fonts_mut(|f| {
                        f.layout_no_wrap(l.text.clone(), font.clone(), color)
                            .size()
                            .x
                    });
                    let target =
                        ((l.rect[2] - l.rect[0]) * size / l.size.max(0.001)) as f32 * zoom * unit;
                    (target - natural) / l.text.chars().count().saturating_sub(1).max(1) as f32
                })
            } else {
                0.
            };
            let gap = line
                .filter(|_| s.align.is_none())
                .map_or(0., |l| indent.gap(ui, l, part, &font, zoom * unit, spacing));
            job.append(
                part,
                gap,
                egui::TextFormat {
                    font_id: font,
                    color,
                    italics: italic && embedded.is_none(),
                    extra_letter_spacing: spacing,
                    underline: if format.underline.unwrap_or(false) {
                        egui::Stroke::new((zoom * 0.7).max(1.), color)
                    } else {
                        egui::Stroke::NONE
                    },
                    strikethrough: if format.strike.unwrap_or(false) {
                        egui::Stroke::new((zoom * 0.7).max(1.), color)
                    } else {
                        egui::Stroke::NONE
                    },
                    background: if format.highlight.unwrap_or(format.background.is_some()) {
                        let c = format.background.unwrap_or([1., 0.9, 0.25]);
                        Color32::from_rgb(
                            (c[0] * 255.) as u8,
                            (c[1] * 255.) as u8,
                            (c[2] * 255.) as u8,
                        )
                    } else {
                        Color32::TRANSPARENT
                    },
                    valign: match script {
                        1 => egui::Align::TOP,
                        -1 => egui::Align::BOTTOM,
                        _ => egui::Align::BOTTOM,
                    },
                    ..Default::default()
                },
            );
        }
        let mut galley = ui.fonts_mut(|f| f.layout_job(job));
        if width.is_finite() || s.line_spacing.is_some() {
            let g = Arc::make_mut(&mut galley);
            let baseline = |r: &egui::epaint::text::PlacedRow| {
                r.pos.y + r.row.glyphs.first().map_or(r.row.size.y * 0.8, |g| g.pos.y)
            };
            let first = g.rows.first().map_or(0., baseline);
            let mut next = first;
            let mut bounds = Rect::NOTHING;
            let mut meshes = Rect::NOTHING;
            // Rich text stores explicit blank lines in its metadata. During
            // a move, align visible rows to the actual PDF baselines.
            let mut moved_rows = self
                .source
                .as_ref()
                .filter(|b| {
                    self.view.rotation == 0
                        && b.rotation.abs() < 0.1
                        && !self.reflow
                        && text == self.original
                        && text.contains("\n\n")
                        && b.rows.iter().filter(|r| !r.is_empty()).count()
                            == g.rows.iter().filter(|r| !r.row.glyphs.is_empty()).count()
                })
                .into_iter()
                .flat_map(|b| b.rows.iter())
                .filter_map(|r| self.lines.get(*r.first()?));
            let anchored = self.source.as_ref().filter(|b| {
                !self.reflow
                    && self.view.rotation == 0
                    && b.rotation.abs() < 0.1
                    && b.rows.len() == g.rows.len()
                    && b.rows.len() > 1
                    && !text.contains("\n\n")
                    && s.rich
                        .iter()
                        .all(|span| span.format.size.is_none() && span.format.script.is_none())
            });
            let list = anchored.filter(|b| {
                s.align.is_none()
                    && b.lines
                        .iter()
                        .any(|i| self.lines.get(*i).is_some_and(TextLine::is_list_marker))
            });
            // Work in the same local writing frame for rotated pages and
            // rotated text. The first baseline is the rotation pivot in draw().
            let angle = self.turned_angle();
            let rotated = self.source.as_ref().filter(|b| {
                (angle.is_some() || self.view.rotation != 0)
                    && !self.reflow
                    && s.align.is_none()
                    && s.line_spacing.is_none()
                    && s.size == s.original_size
                    && s.rich.is_empty()
                    && !text.contains("\n\n")
                    && b.rows.len() == g.rows.len()
            });
            let position = |b: &pdfcraft_edit::TextBlock, i: usize| {
                let [x, y] = self.lines.get(*b.rows.get(i)?.first()?)?.baseline();
                let [x, y] = self.view.user_to_view(x as f32, y as f32);
                Some(Pos2::new(x, y))
            };
            for (index, row) in g.rows.iter_mut().enumerate() {
                if !row.row.glyphs.is_empty()
                    && let Some(source) = moved_rows.next()
                {
                    row.pos.y +=
                        (s.rect[3] - source.baseline()[1]) as f32 * zoom * unit - baseline(row);
                } else if let Some(spacing) = s.line_spacing {
                    row.pos.y += next - baseline(row);
                    let size = s.size as f32 * zoom * unit;
                    next += spacing as f32 * size;
                } else if let Some(block) = anchored
                    && let Some(source) = block.rows[index].first().and_then(|i| self.lines.get(*i))
                {
                    row.pos.y +=
                        (block.rect[3] - source.baseline()[1]) as f32 * zoom * unit - baseline(row);
                }
                row.pos.x = match s.align.unwrap_or(pdfcraft_edit::Align::Left) {
                    pdfcraft_edit::Align::Center if width.is_finite() => {
                        (width - row.row.size.x).max(0.) / 2.
                    }
                    pdfcraft_edit::Align::Right if width.is_finite() => {
                        (width - row.row.size.x).max(0.)
                    }
                    _ => list
                        .and_then(|b| {
                            let line = self.lines.get(*b.rows[index].first()?)?;
                            Some((line.rect[0] - b.rect[0]) as f32 * zoom * unit)
                        })
                        .unwrap_or(0.),
                };
                if let Some(b) = rotated
                    && let Some(p) = position(b, index)
                    && let Some(pivot) = position(b, 0)
                {
                    let offset = if let Some(a) = angle {
                        egui::emath::Rot2::from_angle(-a) * (p - pivot) * zoom
                            + Vec2::new(0., first)
                    } else {
                        (p - s.view_rect(&self.view).min) * zoom
                    };
                    row.pos.x = offset.x;
                    row.pos.y += offset.y - baseline(row);
                }
                bounds = bounds.union(Rect::from_min_size(row.pos, row.row.size));
                meshes = meshes.union(row.row.visuals.mesh_bounds.translate(row.pos.to_vec2()));
            }
            g.rect.max.y = bounds.bottom().max(0.);
            if width.is_finite() {
                g.rect.max.x = g.rect.max.x.max(width);
            }
            g.mesh_bounds = meshes;
        }
        galley
    }
    pub(super) fn toggle_bullets(&mut self) {
        let old = self.selection.draft.clone();
        let cursor = self.cursor.unwrap_or_else(|| {
            egui::text::CCursorRange::one(egui::text::CCursor::new(old.chars().count()))
        });
        let byte = |n| {
            old.char_indices()
                .map(|(i, _)| i)
                .chain(std::iter::once(old.len()))
                .nth(n)
                .unwrap_or(old.len())
        };
        let mut positions = [byte(cursor.primary.index.0), byte(cursor.secondary.index.0)];
        pdfnorris::rich::toggle_bullets(
            &mut self.selection.draft,
            &mut self.selection.rich,
            self.selection.text_range.clone(),
            &mut positions,
        );
        let text = &self.selection.draft;
        let mut cursor = cursor;
        cursor.primary.index = egui::text::CharIndex(text[..positions[0]].chars().count());
        cursor.secondary.index = egui::text::CharIndex(text[..positions[1]].chars().count());
        self.cursor = Some(cursor);
        self.selection.text_range = (!cursor.is_empty())
            .then(|| positions[0].min(positions[1])..positions[0].max(positions[1]));
        self.focus = true;
    }
    pub fn draw(&mut self, ui: &mut egui::Ui, page_rect: Rect, zoom: f32) -> Option<Rect> {
        self.draw_at(ui, page_rect, zoom, None)
    }
    pub(super) fn draw_at(
        &mut self,
        ui: &mut egui::Ui,
        page_rect: Rect,
        zoom: f32,
        drag_offset: Option<Vec2>,
    ) -> Option<Rect> {
        self.background.texture.as_ref()?;
        if !self.fonts_ready(ui.ctx()) {
            return None;
        }
        let local = self.selection.view_rect(&self.view);
        let mut origin = page_rect.min + local.min.to_vec2() * zoom;
        let mut width = local.width().max(4.) * zoom;
        let text = self.selection.draft.clone();
        let angle = self.turned_angle();
        let rotation = egui::emath::Rot2::from_angle(angle.unwrap_or(0.));
        if angle.is_some() {
            let natural = self.layout_ready(ui, &text, zoom, f32::INFINITY).size().x;
            width = natural.max(local.width().max(local.height()) * zoom);
        } else if self.source.as_ref().is_some_and(|b| b.rows.len() == 1)
            && text != self.original
            && !text.contains('\n')
        {
            let natural = self.layout_ready(ui, &text, zoom, f32::INFINITY).size().x;
            width = width
                .max(natural)
                .min((page_rect.right() - origin.x - 12.).max(width));
        }
        let galley = self.layout_ready(ui, &text, zoom, width);
        let height = if angle.is_some() {
            galley.size().y.max(4.)
        } else {
            galley.size().y.max(local.height() * zoom)
        };
        if angle.is_some()
            && let Some(first) = self
                .source
                .as_ref()
                .and_then(|block| block.rows.first())
                .and_then(|row| row.first())
                .and_then(|index| self.lines.get(*index))
        {
            let [x, y] = first.baseline();
            let [x, y] = self.view.user_to_view(x as f32, y as f32);
            let baseline = galley
                .rows
                .first()
                .and_then(|row| row.row.glyphs.first().map(|glyph| row.pos.y + glyph.pos.y))
                .unwrap_or(height * 0.8);
            origin = page_rect.min + Vec2::new(x, y) * zoom - rotation * Vec2::new(0., baseline);
        }
        origin += drag_offset.unwrap_or_default();
        if let Some(block) = &self.source {
            for line in block.lines.iter().filter_map(|i| self.lines.get(*i)) {
                if let Some(([x, y, u, v], thickness)) = line.underline_segment() {
                    let point = |x: f64, y: f64| {
                        let [a, b] = self.view.user_to_view(x as f32, y as f32);
                        page_rect.min + Vec2::new(a, b) * zoom + drag_offset.unwrap_or_default()
                    };
                    let [r, g, b] = line.color.map(|v| (v * 255.).round() as u8);
                    ui.painter().with_clip_rect(page_rect).line_segment(
                        [point(x, y), point(u, v)],
                        egui::Stroke::new(thickness as f32 * zoom, Color32::from_rgb(r, g, b)),
                    );
                }
            }
        }
        let bounds = Rect::from_min_size(Pos2::ZERO, Vec2::new(width.max(galley.size().x), height));
        // Keep document units from the frame that actually painted the glyphs.
        self.displayed_frame = angle.is_none().then(|| bounds.size() / zoom);
        self.screen = [
            bounds.left_top(),
            bounds.right_top(),
            bounds.left_bottom(),
            bounds.right_bottom(),
        ]
        .into_iter()
        .fold(Rect::NOTHING, |rect, point| {
            rect.union(Rect::from_min_max(
                origin + rotation * point.to_vec2(),
                origin + rotation * point.to_vec2(),
            ))
        });
        let paint = |ui: &egui::Ui, galley| {
            ui.painter().with_clip_rect(page_rect).add(
                egui::epaint::TextShape::new(origin, galley, Color32::BLACK)
                    .with_angle(angle.unwrap_or(0.)),
            );
        };
        if self.committed || drag_offset.is_some() {
            paint(ui, galley);
            return Some(self.screen);
        }
        // The UI text widget collapses a selection when a property control takes
        // focus. Restore its last focused caret/selection before returning to it.
        let id = egui::Id::new("direct-text");
        if angle.is_some() {
            let drag = ui.input(|input| {
                let pointer = &input.pointer;
                let start = pointer.press_origin()?;
                let end = pointer.interact_pos()?;
                (pointer.primary_down()
                    && (pointer.primary_pressed() || pointer.delta() != Vec2::ZERO)
                    && self.screen.intersect(ui.clip_rect()).contains(start))
                .then_some((start, end))
            });
            if let Some((start, end)) = drag {
                let cursor_at = |p| galley.cursor_from_pos(rotation.inverse() * (p - origin));
                self.cursor = Some(egui::text::CCursorRange::two(
                    cursor_at(start),
                    cursor_at(end),
                ));
                self.focus = true;
            }
        }
        if self.focus {
            if self.cursor.is_none() {
                self.cursor = self.initial_pointer.take().map(|point| {
                    let point = page_rect.min + (local.min.to_vec2() + point) * zoom;
                    egui::text::CCursorRange::one(
                        galley.cursor_from_pos(rotation.inverse() * (point - origin)),
                    )
                });
            }
            if let Some(cursor) = self.cursor {
                let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
                state.cursor.set_char_range(Some(cursor));
                state.store(ui.ctx(), id);
            }
        }
        let mut buffer = self.selection.draft.clone();
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
            self.layout_ready(ui, text.as_str(), zoom, wrap)
        };
        // Keep egui's input, selection and clipboard handling, then paint its galley
        // and caret in the PDF's coordinates for a turned block.
        let widget_origin = if angle.is_some() {
            ui.clip_rect().right_top()
        } else {
            origin
        };
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("inline-source")
                .max_rect(Rect::from_min_size(
                    widget_origin,
                    Vec2::new(width, 10000.0),
                ))
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
        );
        child.set_clip_rect(ui.clip_rect().intersect(page_rect));
        if angle.is_some() {
            child.set_opacity(0.);
        }
        let mut output = egui::TextEdit::multiline(&mut buffer)
            .id(id)
            .margin(egui::Margin::ZERO)
            .frame(egui::Frame::NONE)
            .desired_width(width)
            .desired_rows(1)
            .layouter(&mut layouter)
            .show(&mut child);
        #[cfg(test)]
        {
            let at = if angle.is_some() {
                origin
            } else {
                output.galley_pos
            };
            self.preview_characters = output
                .galley
                .rows
                .iter()
                .map(|row| {
                    row.glyphs
                        .iter()
                        .map(|glyph| {
                            (
                                glyph.chr,
                                at + rotation * (row.pos.to_vec2() + glyph.pos.to_vec2()),
                            )
                        })
                        .collect()
                })
                .filter(|row: &Vec<_>| row.iter().any(|(c, _)| !c.is_whitespace()))
                .collect();
            self.preview_rows = self
                .preview_characters
                .iter()
                .filter_map(|row| {
                    row.iter()
                        .find(|(c, _)| !c.is_whitespace())
                        .map(|(_, pos)| *pos)
                })
                .collect();
        }
        self.last_layout = Some(output.galley.clone());
        if self.focus {
            output.response.request_focus();
            if !output.response.changed()
                && let Some(cursor) = self.cursor
            {
                output.state.cursor.set_char_range(Some(cursor));
                output.state.clone().store(ui.ctx(), id);
                output.cursor_range = Some(cursor);
            }
            self.focus = false;
        }
        if output.response.changed() {
            let was_empty = self.selection.draft.is_empty();
            pdfnorris::rich::remap(&mut self.selection.rich, &self.selection.draft, &buffer);
            if was_empty {
                pdfnorris::rich::apply(
                    &mut self.selection.rich,
                    0..buffer.len(),
                    &self.selection.typing,
                );
            }
            self.selection.draft = buffer;
        }
        if output.response.has_focus() {
            if let Some(range) = output.cursor_range {
                self.cursor = Some(range);
                self.selection.text_range = if range.is_empty() {
                    None
                } else {
                    pdfnorris::rich::byte_range(
                        &self.selection.draft,
                        range.as_sorted_char_range().start.0..range.as_sorted_char_range().end.0,
                    )
                };
            }
        }
        if angle.is_some() {
            paint(ui, output.galley.clone());
            if output.response.has_focus()
                && let Some(cursor) = self.cursor
            {
                let caret = output.galley.pos_from_cursor(cursor.primary);
                let point = |p: Pos2| origin + rotation * p.to_vec2();
                ui.painter().with_clip_rect(page_rect).line_segment(
                    [point(caret.left_top()), point(caret.left_bottom())],
                    ui.visuals().text_cursor.stroke,
                );
            }
        }
        Some(self.screen)
    }
}

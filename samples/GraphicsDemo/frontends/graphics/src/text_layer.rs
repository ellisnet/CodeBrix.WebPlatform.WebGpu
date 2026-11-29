//! The text layer: TEXT FROM codebrix-webgpu's TEXT FACILITY, drawn as quads through the graphics
//! crate's SpriteBatch - the way a game draws its text. Fonts are bytes from the backend (Roboto
//! and Open Sans); each string is laid out ONCE per device pixel ratio by a GlyphAtlas
//! (codebrix_webgpu::text: shaping, the glyph bitmaps rasterised and packed), the atlas's pixels
//! are uploaded into a texture of the graphics crate (made again when the atlas grows, otherwise
//! only the changed region is written), and every frame the quads are drawn 1:1 in device pixels,
//! the text's origin on a whole pixel, so that the text is as crisp as the atlas made it. What the
//! facility leaves to its caller is done here: the place, the alignment (the centred line), the
//! colour and alpha (the batch's tint), the rotation (each quad turned about the text's origin) and
//! a line drawn at twice its laid-out size (scaled quads, to show what scaling costs).
//!
//! It shows: a ladder of sizes from 12 to 72 CSS pixels; kerning on and off; letter spacing; Open
//! Sans beside Roboto; a tinted, half-transparent line; a centred line; two lines with a line
//! break; characters neither font has (Roboto draws its `.notdef` box, Open Sans's `.notdef` has
//! no ink, both report them); a line turning with the clock; a line at subpixel positions; a
//! PARAGRAPH wrapped in a box three times - aligned left, right and centred (the facility's
//! layout_paragraph and paragraph_quads), each box drawn round it; and the atlas itself, small, in
//! the corner. It is a LAYER of the canvas host: it loads what is there,
//! never clears, and takes its time from the frame.

use codebrix_webgpu::glam::Vec2;
use codebrix_webgpu::text::{layout_paragraph, AtlasPixelFormat, Font, GlyphAtlas, GlyphAtlasOptions, MissingCharacter, ParagraphOptions, ShapingOptions, TextAlign, TextQuads};
use codebrix_webgpu::{CanvasFrame, CanvasRenderer, CanvasTarget, GpuContext};
use codebrix_webgpu_graphics::{BlendPreset, Color4, GpuTexture, GraphicsContext, RectangleF, RgbaTextureOptions, SpriteBatch, SpriteBatchBeginOptions};
use dioxus::prelude::*;

/// The two fonts of the scene, from the backend's bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct TextFonts {
    /// Roboto (its `.notdef` glyph is a box).
    pub roboto: Font,
    /// Open Sans (its `.notdef` glyph has no ink).
    pub open_sans: Font,
}

/// The sizes of the ladder, in CSS pixels.
pub const LADDER_SIZES: [f32; 8] = [12.0, 14.0, 16.0, 20.0, 24.0, 32.0, 48.0, 72.0];
/// The paragraph wrapped in the three boxes.
pub const PARAGRAPH_TEXT: &str = "A paragraph laid out in a box: its lines wrap at spaces, measured with the font's own shaping, and each line is aligned in the box's width.";
/// The width of each paragraph box, in CSS pixels.
pub const PARAGRAPH_WIDTH: f32 = 150.0;

/// The characters neither font has, shown on the "missing" lines.
pub const MISSING_TEXT: &str = "Missing: \u{65E5}\u{672C} (two characters)";

/// What the page shows about the text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextView {
    /// The atlas's size in texels.
    pub atlas_size: (u32, u32),
    /// The glyphs the atlases hold (the whole-pixel atlas and the subpixel one).
    pub glyphs: usize,
    /// How many times an atlas texture was made (the first time, and after each growth).
    pub textures_made: u32,
    /// How many region uploads were written into an existing atlas texture.
    pub region_uploads: u32,
    /// The device pixel ratio the text was last laid out for.
    pub pixel_ratio: f64,
    /// The characters Roboto reported missing.
    pub missing_roboto: Vec<MissingCharacter>,
    /// The characters Open Sans reported missing.
    pub missing_open_sans: Vec<MissingCharacter>,
    /// The quads drawn in the last frame.
    pub quads: usize,
    /// The sprite batch's draw calls in the last frame.
    pub draw_calls: usize,
}

/// How a laid-out text is drawn each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    /// In a colour.
    Plain(Color4),
    /// In a colour that cycles round the hue circle, at half alpha.
    Hue,
    /// Centred on its x (the alignment from the line's width).
    Centred(Color4),
    /// Turning about its origin with the clock.
    Turning(Color4),
    /// At twice the size it was laid out at (its quads scaled about the origin).
    Doubled(Color4),
}

/// One text to draw: which atlas it comes from, where (CSS pixels, as a share of the canvas's
/// width plus a fixed offset, and the baseline from the top) and how.
#[derive(Clone, Debug)]
struct Placed {
    quads: TextQuads,
    font: u64,
    subpixel: bool,
    x_share: f32,
    x: f32,
    y: f32,
    look: Look,
    /// A box to draw round the text (device pixels from its origin), for the paragraphs.
    frame: Option<RectangleF>,
}

/// The two atlases and their textures.
struct Atlases {
    whole: GlyphAtlas,
    subpixel: GlyphAtlas,
    whole_texture: Option<GpuTexture>,
    subpixel_texture: Option<GpuTexture>,
}

/// Draws the text.
pub struct TextRenderer {
    graphics: GraphicsContext,
    fonts: Signal<Option<TextFonts>>,
    view: Signal<TextView>,
    errors: Signal<Vec<String>>,
    batch: Option<SpriteBatch>,
    atlases: Atlases,
    placed: Vec<Placed>,
    laid_out_for: Option<(f64, u64)>,
    textures_made: u32,
    region_uploads: u32,
}

impl TextRenderer {
    /// A renderer drawing with `graphics` the fonts that arrive in `fonts`, publishing what it did
    /// into `view` and every error into `errors`.
    pub fn new(graphics: GraphicsContext, fonts: Signal<Option<TextFonts>>, view: Signal<TextView>, errors: Signal<Vec<String>>) -> TextRenderer {
        let atlases = Atlases {
            // Small to start with, so that the page shows the atlas growing (and the texture made again).
            whole: GlyphAtlas::new(GlyphAtlasOptions { width: 256, height: 256, max_width: 4096, max_height: 4096, format: AtlasPixelFormat::Rgba8, ..GlyphAtlasOptions::default() }),
            subpixel: GlyphAtlas::new(GlyphAtlasOptions { width: 256, height: 256, subpixel_positions: 4, ..GlyphAtlasOptions::default() }),
            whole_texture: None,
            subpixel_texture: None,
        };
        TextRenderer { graphics, fonts, view, errors, batch: None, atlases, placed: Vec::new(), laid_out_for: None, textures_made: 0, region_uploads: 0 }
    }

    fn report(&mut self, error: String) {
        let mut errors = self.errors.write();
        if errors.len() < 20 {
            errors.push(error);
        }
    }

    /// Lays every text of the scene out for a pixel ratio (sizes in device pixels).
    fn lay_out(&mut self, fonts: &TextFonts, ratio: f32) -> Result<(), String> {
        let mut placed = Vec::new();
        let plain = ShapingOptions::default();
        let ink = Color4::new(0.92, 0.94, 1.0, 1.0);
        let soft = Color4::new(0.62, 0.7, 0.85, 1.0);
        let mut add = |atlas: &mut GlyphAtlas, font: &Font, text: &str, size: f32, options: &ShapingOptions, at: (f32, f32, f32), look: Look, subpixel: bool| -> Result<(), String> {
            let quads = atlas.layout_text(font, text, size * ratio, options).map_err(|e| e.to_string())?;
            placed.push(Placed { quads, font: font.id(), subpixel, x_share: at.0, x: at.1, y: at.2, look, frame: None });
            Ok(())
        };
        let whole = &mut self.atlases.whole;
        // THE LADDER, in the left half.
        let mut baseline = 36.0;
        for size in LADDER_SIZES {
            let text = if size <= 24.0 { format!("{size} px  Sphinx of black quartz, judge my vow") } else { format!("{size} px Agile") };
            add(whole, &fonts.roboto, &text, size, &plain, (0.0, 24.0, baseline), Look::Plain(ink), false)?;
            baseline += size * 1.3 + 6.0;
        }
        // THE RIGHT HALF: what the caller does with the quads, and what the facility reports.
        let column = (0.56, 0.0);
        let mut y = 40.0;
        let mut line = |step: f32| {
            let at = y;
            y += step;
            at
        };
        add(whole, &fonts.roboto, "Kerning on:  AVATAR Wave To.", 22.0, &plain, (column.0, column.1, line(32.0)), Look::Plain(ink), false)?;
        add(whole, &fonts.roboto, "Kerning off: AVATAR Wave To.", 22.0, &ShapingOptions { kerning: false, ..ShapingOptions::default() }, (column.0, column.1, line(32.0)), Look::Plain(soft), false)?;
        add(whole, &fonts.roboto, "Letter spacing 4 px", 22.0, &ShapingOptions { letter_spacing: 4.0 * ratio, ..ShapingOptions::default() }, (column.0, column.1, line(34.0)), Look::Plain(ink), false)?;
        add(whole, &fonts.open_sans, "Open Sans, from the backend's bytes too", 22.0, &plain, (column.0, column.1, line(34.0)), Look::Plain(ink), false)?;
        add(whole, &fonts.roboto, "Colour and alpha are the tint", 24.0, &plain, (column.0, column.1, line(36.0)), Look::Hue, false)?;
        add(whole, &fonts.roboto, "Centred by its measured width", 20.0, &plain, (0.78, 0.0, line(34.0)), Look::Centred(Color4::new(1.0, 0.85, 0.4, 1.0)), false)?;
        add(whole, &fonts.roboto, "Two lines, broken\nat a line feed", 20.0, &plain, (column.0, column.1, line(58.0)), Look::Plain(ink), false)?;
        add(whole, &fonts.roboto, MISSING_TEXT, 20.0, &plain, (column.0, column.1, line(28.0)), Look::Plain(Color4::new(1.0, 0.6, 0.6, 1.0)), false)?;
        add(whole, &fonts.open_sans, MISSING_TEXT, 20.0, &plain, (column.0, column.1, line(34.0)), Look::Plain(Color4::new(1.0, 0.6, 0.6, 1.0)), false)?;
        add(whole, &fonts.roboto, "Drawn at twice its size", 16.0, &plain, (column.0, column.1, line(44.0)), Look::Doubled(soft), false)?;
        add(&mut self.atlases.subpixel, &fonts.roboto, "Subpixel positions (4 steps): illegible little lines", 13.0, &plain, (column.0, column.1, line(26.0)), Look::Plain(ink), true)?;
        add(whole, &fonts.roboto, "Whole-pixel positions: illegible little lines", 13.0, &plain, (column.0, column.1, line(48.0)), Look::Plain(ink), false)?;
        add(whole, &fonts.roboto, "Turning with the clock", 26.0, &plain, (0.70, 0.0, line(0.0) + 40.0), Look::Turning(Color4::new(0.55, 1.0, 0.75, 1.0)), false)?;
        // THE PARAGRAPHS: one text wrapped in a box three times, left, right and centred, below the
        // ladder. The paragraph's origin is its first baseline: the box's top is `ascent` above it.
        let top = baseline + 8.0;
        for (index, align) in [TextAlign::Left, TextAlign::Right, TextAlign::Center].into_iter().enumerate() {
            let options = ParagraphOptions { width: PARAGRAPH_WIDTH * ratio, align, ..ParagraphOptions::default() };
            let paragraph = layout_paragraph(&fonts.roboto, PARAGRAPH_TEXT, 14.0 * ratio, &options);
            let quads = whole.paragraph_quads(&fonts.roboto, &paragraph).map_err(|e| e.to_string())?;
            let frame = RectangleF::new(0.0, -paragraph.ascent, paragraph.box_width, paragraph.height);
            let x = 24.0 + index as f32 * (PARAGRAPH_WIDTH + 14.0);
            placed.push(Placed { quads, font: fonts.roboto.id(), subpixel: false, x_share: 0.0, x, y: top + paragraph.ascent / ratio, look: Look::Plain(ink), frame: Some(frame) });
        }
        self.placed = placed;
        Ok(())
    }

    /// Brings an atlas's texture in step with the atlas: made (again) when there is none or the
    /// atlas has grown, otherwise only the changed region written.
    fn upload(graphics: &GraphicsContext, batch: &mut SpriteBatch, atlas: &mut GlyphAtlas, texture: &mut Option<GpuTexture>, made: &mut u32, uploads: &mut u32) -> Result<(), String> {
        let stale = texture.as_ref().is_none_or(|t| (t.width(), t.height()) != atlas.size());
        if stale {
            if let Some(old) = texture.take() {
                batch.forget(&old);
            }
            atlas.take_dirty();
            let made_now = graphics
                .create_texture_from_rgba(atlas.width(), atlas.height(), atlas.pixels(), RgbaTextureOptions { mipmaps: false, srgb: false, label: Some("glyph atlas".to_string()) })
                .map_err(|e| e.to_string())?;
            *texture = Some(made_now);
            *made += 1;
        } else if let Some(texture) = texture.as_ref() {
            if atlas.upload_to(graphics.queue(), texture.handle())? {
                *uploads += 1;
            }
        }
        Ok(())
    }
}

/// A colour of the hue circle (`turn` 0..1), fully saturated, linear, at an alpha.
fn hue(turn: f32, alpha: f32) -> Color4 {
    let h = turn.rem_euclid(1.0) * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    Color4::new(r, g, b, alpha)
}

/// The atlas rectangle of a quad as the batch takes it.
fn source(q: &codebrix_webgpu::text::GlyphQuad) -> RectangleF {
    RectangleF::new(q.source.x as f32, q.source.y as f32, q.source.width as f32, q.source.height as f32)
}

impl CanvasRenderer for TextRenderer {
    fn prepare(&mut self, _context: &GpuContext, _target: &CanvasTarget) {
        match SpriteBatch::new(&self.graphics) {
            Ok(batch) => self.batch = Some(batch),
            Err(error) => self.report(error.to_string()),
        }
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let Some(fonts) = self.fonts.peek().clone() else { return };
        let ratio = frame.info.pixel_ratio;
        let time = frame.info.time as f32;
        let (width, height) = (frame.info.width as f32, frame.info.height as f32);
        let key = (ratio, fonts.roboto.id());
        if self.laid_out_for != Some(key) {
            match self.lay_out(&fonts, ratio as f32) {
                Ok(()) => self.laid_out_for = Some(key),
                Err(error) => {
                    self.report(error);
                    return;
                }
            }
        }
        let graphics = self.graphics.clone();
        let mut failures = Vec::new();
        let mut counts = (0, 0);
        if let Some(batch) = self.batch.as_mut() {
            for (atlas, texture) in [(&mut self.atlases.whole, &mut self.atlases.whole_texture), (&mut self.atlases.subpixel, &mut self.atlases.subpixel_texture)] {
                if let Err(error) = TextRenderer::upload(&graphics, batch, atlas, texture, &mut self.textures_made, &mut self.region_uploads) {
                    failures.push(error);
                }
            }
            let (Some(whole), Some(subpixel)) = (self.atlases.whole_texture.as_ref(), self.atlases.subpixel_texture.as_ref()) else { return };
            let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
            match graphics_frame.begin_render_pass(None, None) {
                Ok(mut pass) => {
                    // Device pixels (identity transform): the quads are in device pixels already.
                    let options = SpriteBatchBeginOptions { blend: BlendPreset::AlphaBlend, ..SpriteBatchBeginOptions::default() };
                    if let Err(error) = batch.begin(&pass, options) {
                        failures.push(error.to_string());
                    }
                    let r = ratio as f32;
                    for item in &self.placed {
                        let texture = if item.subpixel { subpixel } else { whole };
                        // The origin on a whole device pixel: crisp glyphs.
                        let mut origin = Vec2::new((item.x_share * width + item.x * r).round(), (item.y * r).round());
                        let tint = match item.look {
                            Look::Plain(c) | Look::Centred(c) | Look::Turning(c) | Look::Doubled(c) => c,
                            Look::Hue => hue(time * 0.1, 0.6),
                        };
                        if let Look::Centred(_) = item.look {
                            origin.x = (origin.x - item.quads.metrics.width / 2.0).round();
                        }
                        if let Some(frame) = item.frame {
                            batch.draw_rectangle(RectangleF::new(origin.x + frame.x - 4.0 * r, origin.y + frame.y - 4.0 * r, frame.width + 8.0 * r, frame.height + 8.0 * r), Color4::new(0.3, 0.35, 0.5, 1.0), 1.0);
                        }
                        for q in &item.quads.quads {
                            match item.look {
                                Look::Turning(_) => {
                                    // Each quad turned about the TEXT's origin (clockwise, y down).
                                    let angle = (time * 0.6).sin() * 0.5;
                                    let (s, c) = angle.sin_cos();
                                    let offset = Vec2::new(q.x * c - q.y * s, q.x * s + q.y * c);
                                    batch.draw_rotated(texture, origin + offset, source(q), tint, angle, Vec2::ZERO, Vec2::ONE);
                                }
                                Look::Doubled(_) => batch.draw_region(texture, RectangleF::new(origin.x + q.x * 2.0, origin.y + q.y * 2.0, q.width * 2.0, q.height * 2.0), source(q), tint),
                                _ => batch.draw_region(texture, RectangleF::new(origin.x + q.x, origin.y + q.y, q.width, q.height), source(q), tint),
                            }
                        }
                    }
                    // THE ATLAS ITSELF, small, at the bottom right, on a dark panel.
                    let side = (220.0 * r).min(height * 0.3);
                    let panel = RectangleF::new(width - side - 16.0 * r, height - side - 16.0 * r, side, side);
                    batch.fill_rectangle(panel, Color4::new(0.0, 0.0, 0.0, 1.0));
                    batch.draw(whole, panel, Color4::WHITE);
                    batch.draw_rectangle(panel, Color4::new(0.3, 0.35, 0.5, 1.0), 1.0);
                    if let Err(error) = batch.end(&mut pass) {
                        failures.push(error.to_string());
                    }
                    counts = (batch.last_quad_count(), batch.last_draw_call_count());
                }
                Err(error) => failures.push(error.to_string()),
            };
        }
        for error in failures {
            self.report(error);
        }
        for error in graphics.take_errors() {
            self.report(error.to_string());
        }
        // What each font reported missing (its "missing" line).
        let missing = |font: &Font| self.placed.iter().find(|p| p.font == font.id() && p.quads.has_missing_characters()).map(|p| p.quads.missing.clone()).unwrap_or_default();
        let view = TextView {
            atlas_size: self.atlases.whole.size(),
            glyphs: self.atlases.whole.glyph_count() + self.atlases.subpixel.glyph_count(),
            textures_made: self.textures_made,
            region_uploads: self.region_uploads,
            pixel_ratio: ratio,
            missing_roboto: missing(&fonts.roboto),
            missing_open_sans: missing(&fonts.open_sans),
            quads: counts.0,
            draw_calls: counts.1,
        };
        if *self.view.peek() != view {
            self.view.set(view);
        }
    }
}

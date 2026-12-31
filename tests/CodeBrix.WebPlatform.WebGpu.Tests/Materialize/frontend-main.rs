//! The test frontend of the real-materialize tests: it names the first-party crate
//! codebrix-webgpu and uses its public API (the context, the canvas host with two layers and one
//! clock with a named point in time, renderers that draw with wgpu directly, the input, the "not
//! available" message, the frame loop and the maths; a layer with a time scale of its own, the tap
//! count and its options, a redraw request on a canvas that idles while paused, a decorative
//! canvas, and the target of a texture that is not a canvas; and the platform's shared timeline:
//! a clock provider written against `codebrix_webplatform::timeline` registered through
//! `codebrix_webgpu::timeline` - the same module, so one registry -, a clock that controls it and
//! one that follows it, sounds at named points, and a layer reading the frame's timeline and the
//! sound analysis; and the text facility: a font from bytes, its metrics and character map,
//! shaping, measuring, outlines, rasterising, a glyph atlas laying text out into quads and
//! uploaded into a texture; and the key events' physical position, repeat flag and modifiers, a
//! layer claiming keys by physical code through a KeyClaims set it changes at run time, the
//! browser's own movement values and the pointer-lock flag of a move, a cancelled pointer, and
//! the frame's animation-frame timestamp; the frame's displayed CSS size, the surface's scale
//! within the device's largest texture and its surface ratio; and a boundary that lets the page's
//! device go when the page is hidden, and graphics memory freed with its last holder), so that
//! `cargo check --offline --target wasm32-unknown-unknown` proves a frontend can build with it
//! from the materialized vendor folder alone. It is compiled, never run.

use codebrix_webgpu::math::{Mat4, Quat, Vec3};
use codebrix_webgpu::{
    wgpu, CanvasClock, CanvasFrame, CanvasInput, CanvasLayers, CanvasRenderer, CanvasTarget, FrameLoop, GpuContext, GpuOwned, GpuPending, GpuUnavailable, HiddenPage, KeyClaims,
    ModifierKeys, RendererHandle, SurfaceFailure, TapOptions, WebGpuBoundary, WebGpuCanvas, WebGpuPending, WebGpuUnavailable,
};
use codebrix_webgpu::{use_gpu, AnalysisRequest, AudioAnalysis, FrameTimeline, DEFAULT_SOUND_LEAD};
use dioxus::prelude::*;
use std::rc::Rc;

/// A layer that keeps a model matrix turning with the clock and records a pass over the target.
struct Spinner {
    format: Option<wgpu::TextureFormat>,
    model: Mat4,
    shown: bool,
    /// The keys this layer keeps from the page (by physical code), changed at run time.
    claims: KeyClaims,
    /// Relative mouse look under pointer lock, from the browser's own movement values.
    look: (f64, f64),
    /// The last animation-frame timestamp, handed on as a per-frame call would be.
    last_timestamp_ms: f64,
}

impl CanvasRenderer for Spinner {
    fn prepare(&mut self, _context: &GpuContext, target: &CanvasTarget) {
        self.format = Some(target.format);
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        self.model = Mat4::from_translation(Vec3::new(0.0, 0.0, -2.0)) * Mat4::from_quat(Quat::from_rotation_z(frame.info.time as f32));
        // The browser's requestAnimationFrame timestamp (milliseconds, never paused or scaled).
        let since_last_ms = frame.info.timestamp_ms - self.last_timestamp_ms;
        self.last_timestamp_ms = frame.info.timestamp_ms;
        // The displayed size and the surface's scale: a point in CSS pixels to surface pixels, the
        // same factor on both axes (also when the surface was made smaller to fit the device).
        let (css_width, css_height, surface_scale) = (frame.info.css_width, frame.info.css_height, frame.info.surface_scale);
        let centre = (css_width * 0.5 * frame.info.surface_ratio(), css_height * 0.5 * frame.info.surface_ratio());
        if frame.point_crossed("title in") {
            self.shown = true;
        }
        let red = if self.shown { self.model.to_cols_array()[0] as f64 } else { 0.0 };
        // Read what the frame says before a pass borrows its encoder.
        let point = (frame.since_point("title in"), frame.point_reached("title in"), frame.point_time("title in"));
        let _pass = frame.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("test layer"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: frame.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let _ = (red, self.format, point, since_last_ms, centre, surface_scale);
    }

    fn input(&mut self, input: &CanvasInput) {
        match input {
            CanvasInput::KeyDown { key, .. } if key == "r" => self.shown = false,
            // The physical key position (the same key on any layout) and the auto-repeat flag.
            CanvasInput::KeyDown { code, repeat: false, .. } if code == "KeyW" => self.shown = true,
            CanvasInput::KeyUp { code, .. } if code == "KeyW" => self.shown = false,
            // The modifier keys of a key event; Escape gives Tab back to the page.
            CanvasInput::KeyDown { code, modifiers, .. } if code == "KeyR" && modifiers.shift => self.claims.claim("Tab"),
            CanvasInput::KeyUp { code, modifiers, .. } if code == "Escape" && modifiers == &ModifierKeys::NONE => {
                self.claims.release("Tab");
            }
            // A double-click or a double tap.
            CanvasInput::PointerDown { tap_count: 2, .. } => self.shown = !self.shown,
            // Under pointer lock the position stands still: the browser's movement values count.
            CanvasInput::PointerMove { movement_x, movement_y, pointer_locked: true, .. } => self.look = (self.look.0 + movement_x, self.look.1 + movement_y),
            // A cancelled pointer ends its press without a click.
            CanvasInput::PointerUp { cancelled: true, .. } => self.shown = false,
            // The wheel's place over the canvas and the modifiers held with it.
            CanvasInput::Wheel { delta_y, x, y, modifiers, .. } if modifiers.ctrl => self.look = (self.look.0 + x * delta_y, self.look.1 + y),
            _ => {}
        }
    }

    fn claims_key(&mut self, code: &str, modifiers: ModifierKeys) -> bool {
        self.claims.claims(code, modifiers)
    }

    // The wheel is left to the page outside the left half and with Alt held.
    fn claims_wheel(&mut self, x: f64, _y: f64, modifiers: ModifierKeys) -> bool {
        x < 400.0 && !modifiers.alt
    }

    fn surface_failed(&mut self, failure: &SurfaceFailure) {
        let _ = failure.to_string();
    }
}

// BEGIN the shared timeline (the platform's `timeline` module; nothing of any sound library).

/// A timeline of the application's own, written against the platform crate's path to the module.
struct StillTimeline;

impl codebrix_webplatform::timeline::ClockProvider for StillTimeline {
    fn now(&self) -> f64 {
        0.0
    }

    fn time_at_frame(&self, timestamp_ms: f64) -> f64 {
        timestamp_ms / 1000.0
    }

    fn state(&self) -> codebrix_webplatform::timeline::TimelineState {
        codebrix_webplatform::timeline::TimelineState::NotStarted
    }

    fn rate(&self) -> f64 {
        1.0
    }

    fn pause(&self) {}

    fn resume(&self) {}

    fn seek(&self, _seconds: f64) {}

    fn set_rate(&self, _rate: f64) {}

    // It reports its moves: it never makes one (a seek is ignored), so the count stays at 1.
    fn seek_count(&self) -> u64 {
        1
    }
}

/// A visualizer layer: it reads the frame's timeline and the sound's analysis as plain numbers.
struct Visualizer {
    level: f32,
}

impl CanvasRenderer for Visualizer {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let request = AnalysisRequest { spectrum_bands: 16, waveform_samples: 64, ..AnalysisRequest::default() };
        let analysis: Option<AudioAnalysis> = frame.audio_analysis(&request);
        let timeline: Option<FrameTimeline> = frame.timeline;
        let following = timeline.is_some_and(|t| t.following && !t.controlling);
        self.level = analysis.map_or(0.0, |a| if a.beat { a.loudness } else { a.spectrum.first().copied().unwrap_or(0.0) });
        let _ = (following, timeline.map(|t| (t.time, t.state)));
    }
}

/// The page's timeline joined to two clocks: one controls it, one follows it at its own speed.
fn shared_timeline_clocks() -> (CanvasClock, CanvasClock) {
    // Registered through codebrix-webgpu's re-export: the same registry as the platform crate's.
    codebrix_webgpu::timeline::register_clock_provider(Rc::new(StillTimeline));
    let controller = CanvasClock::new();
    controller.set_controls_timeline(true);
    controller.define_point("drop", 8.0);
    controller.play_sound_at_point("drop", "bass");
    controller.stop_sound_at_point("drop", "intro");
    controller.set_sound_lead(DEFAULT_SOUND_LEAD * 2.0);
    let follower = CanvasClock::new();
    follower.set_speed(0.5);
    follower.set_follows_timeline(true);
    let _ = (controller.controls_timeline(), follower.follows_timeline(), follower.timeline(), controller.sound_lead());
    let _ = controller.audio_analysis(&AnalysisRequest::default());
    if !controller.remove_sound_cues("never defined") {
        controller.stop_cued_sounds();
    }
    (controller, follower)
}

#[component]
fn Visualized(context: GpuContext) -> Element {
    let clocks = use_hook(shared_timeline_clocks);
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(Visualizer { level: 0.0 })));
    let following = use_hook(|| CanvasLayers::single(RendererHandle::new(Visualizer { level: 0.0 })));
    rsx! {
        WebGpuCanvas { context: context.clone(), layers, clock: clocks.0.clone(), class: "visualizer" }
        WebGpuCanvas { context, layers: following, clock: clocks.1.clone(), class: "follower" }
    }
}

// END the shared timeline.

// BEGIN the text facility (codebrix_webgpu::text).

/// A layer that lays text out through a glyph atlas and keeps the atlas's texture up to date (it
/// would draw the quads with a pipeline of its own; the font's bytes come from the application).
struct Caption {
    font: Option<codebrix_webgpu::text::Font>,
    atlas: codebrix_webgpu::text::GlyphAtlas,
    texture: Option<wgpu::Texture>,
    quads: Option<codebrix_webgpu::text::TextQuads>,
}

impl Caption {
    fn new(bytes: Vec<u8>) -> Caption {
        use codebrix_webgpu::text::{AtlasPixelFormat, Font, GlyphAtlas, GlyphAtlasOptions};
        let font = Font::from_bytes(bytes).or_else(|_| Font::from_collection(Vec::new(), 1)).ok();
        let atlas = GlyphAtlas::new(GlyphAtlasOptions { format: AtlasPixelFormat::Rgba8Premultiplied, subpixel_positions: 2, ..GlyphAtlasOptions::default() });
        Caption { font, atlas, texture: None, quads: None }
    }
}

impl CanvasRenderer for Caption {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        // The host's clear colour this frame (linear, premultiplied).
        let _ = (frame.clear_color.r, frame.clear_color.a);
        use codebrix_webgpu::text::{glyph_outline, measure_text, rasterize_glyph, rasterize_outline, shape_text, AtlasError, GlyphOutline, MissingCharacter, OutlineCommand, ShapingOptions, MAX_RASTER_SIZE};
        let Some(font) = self.font.clone() else { return };
        let size = 24.0 * frame.info.pixel_ratio as f32;
        let options = ShapingOptions { kerning: true, letter_spacing: 0.5, ..ShapingOptions::default() };
        let metrics = font.metrics(size);
        let shaped = shape_text(&font, "Score: 1200", size, &options);
        let measured = measure_text(&font, "Score\n1200", size, &ShapingOptions::default());
        let missing: Vec<MissingCharacter> = font.missing_characters("Score \u{65E5}");
        let glyph = font.glyph_for_char('S').unwrap_or(0);
        let outline: GlyphOutline = glyph_outline(&font, glyph);
        let moves = outline.commands.iter().filter(|c| matches!(c, OutlineCommand::MoveTo { .. })).count();
        let bitmap = rasterize_glyph(&font, glyph, size, 0.25);
        let own = rasterize_outline(&GlyphOutline::from_commands(outline.commands.clone()), font.units_per_em(), size.min(MAX_RASTER_SIZE), 0.0);
        let _ = (metrics.line_height, shaped.width, shaped.right_to_left, measured.line_widths, missing, moves, bitmap.is_empty(), own.left, font.family_name(), font.glyph_advance(glyph, size), font.has_char('?'));
        // A bitmap of the caller's own packed under the caller's own key (insert_bitmap).
        let _ = self.atlas.insert_bitmap(&own).map(|placed| (placed.rect, placed.left, placed.top));
        match self.atlas.layout_text(&font, "Score: 1200\nLives: 3", size, &options) {
            Ok(quads) => {
                for quad in &quads.quads {
                    let _ = (quad.source.uv(self.atlas.width(), self.atlas.height()), quad.x, quad.y, quad.width, quad.height, quad.is_missing, quad.line, quad.text_index, quad.glyph_id);
                }
                let line = &quads.lines[0];
                let _ = (line.width, line.baseline, line.first_quad, line.quad_count, line.right_to_left, quads.ink_bounds(), quads.has_missing_characters(), quads.metrics.height);
                self.quads = Some(quads);
            }
            Err(AtlasError::Full { .. }) => self.atlas.clear(),
            Err(error) => {
                let _ = error.to_string();
            }
        }
        // A paragraph: wrapped in a box, aligned, limited, shrunk to fit; outlines and quads.
        {
            use codebrix_webgpu::text::{fit_paragraph, layout_paragraph, LineEnd, Paragraph, ParagraphFit, ParagraphGlyph, ParagraphLine, ParagraphOptions, TextAlign};
            let box_options = ParagraphOptions { width: 200.0, align: TextAlign::Center, break_anywhere: false, max_lines: Some(3), max_height: Some(120.0), shaping: options.clone() };
            let paragraph: Paragraph = layout_paragraph(&font, "A paragraph that wraps at spaces\nand at line feeds", size, &box_options);
            let right = layout_paragraph(&font, "right", size, &ParagraphOptions { align: TextAlign::Right, break_anywhere: true, ..ParagraphOptions::default() });
            let fit: ParagraphFit = fit_paragraph(&font, "Shrink me to fit", 8.0, size, &box_options);
            for line in &paragraph.lines {
                let line: &ParagraphLine = line;
                let broken = matches!(line.end, LineEnd::WordBroken) || matches!(line.end, LineEnd::Wrapped | LineEnd::LineBreak | LineEnd::TextEnd);
                let _ = (line.text_start, line.text_end, line.next_start, line.width, line.x, line.baseline, line.right_to_left, broken);
            }
            for (index, _) in paragraph.lines.iter().enumerate() {
                for glyph in paragraph.line_glyphs(index) {
                    let glyph: &ParagraphGlyph = glyph;
                    let path = glyph_outline(&font, glyph.glyph_id);
                    let _ = (glyph.x, glyph.y, glyph.advance, glyph.text_index, glyph.line, glyph.is_missing, path.bounds);
                }
            }
            let _ = (paragraph.size, paragraph.box_width, paragraph.align, paragraph.content_width, paragraph.height, paragraph.ascent, paragraph.descent, paragraph.line_height, paragraph.truncated, paragraph.text_end, paragraph.missing.len(), paragraph.fits(), paragraph.has_missing_characters(), paragraph.glyphs.len());
            let _ = (right.lines.len(), fit.size, fit.fits, fit.paragraph.lines.len());
            match self.atlas.paragraph_quads(&font, &paragraph) {
                Ok(quads) => {
                    let _ = (quads.quads.len(), quads.lines.len(), quads.metrics.line_count);
                }
                Err(error) => {
                    let _ = error.to_string();
                }
            }
        }
        // The atlas's texture: made again when the atlas has grown, otherwise only the changed
        // region is written.
        let size_now = self.atlas.size();
        let stale = self.texture.as_ref().is_none_or(|t| (t.width(), t.height()) != size_now);
        if stale {
            self.texture = Some(self.atlas.create_texture(frame.context.device(), frame.context.queue(), Some("glyph atlas")));
        } else if let Some(texture) = &self.texture {
            if let Err(message) = self.atlas.upload_to(frame.context.queue(), texture) {
                let _ = message;
            }
        }
        let _ = (self.atlas.revision(), self.atlas.glyph_count(), self.atlas.texture_format(), self.atlas.dirty_region(), self.atlas.region_pixels(codebrix_webgpu::text::AtlasRect::new(0, 0, 4, 4)).len(), self.atlas.glyph(&font, 0, size).map(|g| (g.rect, g.left, g.top)));
    }
}

#[component]
fn Captioned(context: GpuContext) -> Element {
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(Caption::new(Vec::new()))));
    rsx! { WebGpuCanvas { context, layers, class: "caption" } }
}

// END the text facility.

// BEGIN letting graphics memory go (the page's device when the page is hidden; what a layer owns).

/// A layer with a picture and a buffer of its own: their memory goes with the layer.
struct Owner {
    picture: Option<GpuOwned<wgpu::Texture>>,
    numbers: Option<GpuOwned<wgpu::Buffer>>,
}

impl CanvasRenderer for Owner {
    fn prepare(&mut self, context: &GpuContext, target: &CanvasTarget) {
        let size = wgpu::Extent3d { width: 64, height: 64, depth_or_array_layers: 1 };
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let picture = context.device().create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: target.format, usage, view_formats: &[] });
        self.picture = Some(GpuOwned::new(picture));
        let numbers = context.device().create_buffer(&wgpu::BufferDescriptor { label: None, size: 256, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        self.numbers = Some(GpuOwned::new(numbers));
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        if let (Some(picture), Some(numbers)) = (&self.picture, &self.numbers) {
            // It is used as the `wgpu` object it holds; a clone is another holder.
            let view = picture.clone().create_view(&wgpu::TextureViewDescriptor::default());
            frame.context.queue().write_buffer(numbers, 0, &[0; 16]);
            let _ = (view, picture.is_same(&picture.clone()));
        }
    }

    fn input(&mut self, input: &CanvasInput) {
        match input {
            // Handed to code that may keep it: left to the browser.
            CanvasInput::KeyDown { code, .. } if code == "KeyL" => self.picture.iter().for_each(GpuOwned::leave_to_browser),
            // Freed at once.
            CanvasInput::KeyDown { code, .. } if code == "KeyD" => self.numbers.iter().for_each(GpuOwned::destroy),
            _ => {}
        }
    }
}

/// The page's scenes, their device let go when the visitor leaves for another page. The button destroys
/// it by hand.
#[component]
fn LettingGo() -> Element {
    rsx! {
        WebGpuBoundary { when_page_hides: HiddenPage::ReleaseDevice, OwnerScene {} }
        WebGpuBoundary { when_page_hides: HiddenPage::ReleaseDeviceAndReload, fallback: |_| rsx! { p { "No WebGPU" } }, OwnerScene {} }
        WebGpuBoundary { OwnerScene {} }
    }
}

#[component]
fn OwnerScene() -> Element {
    let context = use_gpu();
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(Owner { picture: None, numbers: None })));
    let device = context.clone();
    rsx! {
        WebGpuCanvas { context, layers }
        button { onclick: move |_| device.destroy(), "Let the device go" }
    }
}

// END letting graphics memory go.

// BEGIN the time before the browser has answered: the standard text in a boundary, beside the
// application's own words, on its own for a question the application asks itself, and as words.
#[component]
fn NotAnsweredYet() -> Element {
    let has_webgpu = use_resource(codebrix_webplatform::browser::has_webgpu_adapter);
    rsx! {
        WebGpuBoundary {
            pending: rsx! { WebGpuPending { class: "area", heading_class: "title", text_class: "text" } },
            fallback: |reason| rsx! { WebGpuUnavailable { reason, class: "area" } },
            OwnerScene {}
        }
        WebGpuBoundary {
            pending: rsx! {
                p { "What the area shows." }
                WebGpuPending {}
            },
            OwnerScene {}
        }
        match has_webgpu() {
            None => rsx! { WebGpuPending { class: "area" } },
            Some(true) => rsx! { p { "The piece that draws" } },
            Some(false) => rsx! { p { "The still" } },
        }
        p { title: GpuPending::TITLE, "{GpuPending::TEXT}" }
    }
}
// END the time before the browser has answered.

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_hook(run_and_stop_a_frame_loop);
    let gpu = use_resource(GpuContext::request);
    let state = gpu.read();
    match &*state {
        None => rsx! { p { "Asking the browser for a WebGPU adapter..." } },
        Some(Err(reason)) => rsx! { WebGpuUnavailable { reason: reason.clone(), class: "notice" } },
        Some(Ok(context)) => rsx! {
            Scene { context: context.clone() }
            Visualized { context: context.clone() }
            Captioned { context: context.clone() }
        },
    }
}

#[component]
fn Scene(context: GpuContext) -> Element {
    let clock = use_hook(|| {
        let clock = CanvasClock::new();
        clock.define_point("title in", 4.0);
        clock
    });
    let layers = use_hook(|| {
        let bottom = RendererHandle::new(Spinner { format: None, model: Mat4::IDENTITY, shown: false, claims: KeyClaims::of(["PageUp", "PageDown"]), look: (0.0, 0.0), last_timestamp_ms: 0.0 });
        let mut all_keys = KeyClaims::new();
        all_keys.set_codes(vec!["KeyS".to_string()]);
        all_keys.set_keep_browser_shortcuts(false);
        let top = RendererHandle::new(Spinner { format: None, model: Mat4::IDENTITY, shown: false, claims: all_keys, look: (0.0, 0.0), last_timestamp_ms: 0.0 });
        let layers = CanvasLayers::new(vec![bottom, top.clone()]);
        // The top layer runs at twice the clock's speed.
        let _ = (layers.set_time_scale(&top, 2.0), layers.time_scale(&top));
        layers
    });
    // The page changes what a layer draws while the clock may be paused: draw it once more.
    let redraw = {
        let layers = layers.clone();
        move |_| layers.request_redraw()
    };
    // A texture that is not a canvas surface takes the canvas's convention.
    let offscreen = CanvasTarget::offscreen(wgpu::TextureFormat::Rgba8UnormSrgb);
    let ornament = use_hook(|| CanvasLayers::single(RendererHandle::new(Spinner { format: Some(offscreen.format), model: Mat4::IDENTITY, shown: true, claims: KeyClaims::default(), look: (0.0, 0.0), last_timestamp_ms: 0.0 })));
    let name = context.adapter_info().name;
    let pause = {
        let clock = clock.clone();
        move |_| {
            clock.toggle();
        }
    };
    rsx! {
        WebGpuCanvas { context: context.clone(), layers, clock: clock.clone(), class: "canvas", label: "A test canvas", idle_when_paused: true, tap_options: TapOptions { interval_ms: 400.0, ..TapOptions::default() } }
        WebGpuCanvas { context, layers: ornament, clock: clock.clone(), class: "ornament", transparent: true, interactive: false }
        button { onclick: pause, "Pause" }
        button { onclick: redraw, "Redraw" }
        p { "{name} - {GpuUnavailable::TITLE}" }
        LettingGo {}
        NotAnsweredYet {}
    }
}

/// The frame loop on its own (an application may run one without a canvas).
fn run_and_stop_a_frame_loop() {
    let frame_loop = FrameLoop::start(|_time| {});
    frame_loop.stop();
}

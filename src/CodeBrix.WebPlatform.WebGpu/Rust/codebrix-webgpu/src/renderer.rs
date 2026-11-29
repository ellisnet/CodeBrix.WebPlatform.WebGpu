//! What a page plugs into the canvas host: a [`CanvasRenderer`] that draws each frame with the
//! `wgpu` device directly, the handle the host component takes it by, and what the host hands it
//! (the frame, its timing, and the reason a canvas could not become a surface).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use codebrix_webplatform_types::timeline::{self, AnalysisRequest, AudioAnalysis};

use crate::clock::FrameTimeline;
use crate::context::GpuContext;
use crate::input::{CanvasInput, ModifierKeys};
use crate::time_points::TimePoints;

/// The timing and size of one frame. The time comes from ONE clock, the canvas's
/// [`CanvasClock`](crate::CanvasClock), derived from the browser's animation-frame timestamps
/// and scaled, paused or moved by that clock: every layer of the canvas sees the same values in
/// the same frame, so layers drawn by different crates stay in step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameInfo {
    /// The frame's number on the clock, from 1 (frames are counted while the clock is paused).
    pub number: u64,
    /// The clock's time, in seconds (0 at the first frame, unless the clock was moved).
    pub time: f64,
    /// Clock seconds since the previous frame (0 for the first, while paused, and for the frame
    /// after a resume or a seek).
    pub delta: f64,
    /// The clock's time at the previous frame (None for the first frame).
    pub previous_time: Option<f64>,
    /// The surface's width in pixels: the canvas's displayed width times `pixel_ratio`, times
    /// `surface_scale` (below 1 only for a surface larger than the device's largest texture).
    pub width: u32,
    /// The surface's height in pixels (as `width`).
    pub height: u32,
    /// Device pixels per CSS pixel (the browser's `devicePixelRatio`).
    pub pixel_ratio: f64,
    /// The canvas's displayed width in CSS pixels, as the host read it for this frame (the size
    /// the surface was made from; Not in C#).
    pub css_width: f64,
    /// The canvas's displayed height in CSS pixels (as `css_width`; Not in C#).
    pub css_height: f64,
    /// Surface pixels per DEVICE pixel (Not in C#): 1, unless the displayed size times the pixel
    /// ratio is larger than the device's largest texture (`max_texture_dimension_2d`); then the
    /// host makes BOTH sides smaller by this one factor (below 1), so the surface keeps the
    /// canvas's aspect, and the browser stretches it over the canvas. Surface pixels per CSS pixel
    /// are [`surface_ratio`](Self::surface_ratio) on both axes.
    pub surface_scale: f64,
    /// The browser's animation-frame timestamp, in milliseconds on the `performance.now()` scale:
    /// the argument of the `requestAnimationFrame` callback that drew this frame (Not in C#). The
    /// page's own time - never paused, scaled or moved by the clock, and the same for every layer
    /// (whatever its time scale) and every canvas in one animation frame. Hand it to what needs a
    /// per-frame call with the frame's timestamp (an audio engine's update, say), so that the page
    /// runs one animation-frame loop instead of two.
    pub timestamp_ms: f64,
}

impl FrameInfo {
    /// Surface pixels per CSS pixel, the same on both axes: `pixel_ratio * surface_scale` (the
    /// pixel ratio itself unless the surface was made smaller to fit the device's largest
    /// texture). Not in C#.
    pub fn surface_ratio(&self) -> f64 {
        self.pixel_ratio * self.surface_scale
    }
}

/// What every renderer of a canvas draws into, decided in ONE place - the canvas host - so that
/// two renderers (two crates) can never disagree about colour encoding or alpha:
///
/// - `format` is the format of the frame's view and of every render pipeline that draws into
///   it: the sRGB form of the browser's preferred canvas format (`Bgra8UnormSrgb` or
///   `Rgba8UnormSrgb`). Shaders write LINEAR colour; the view encodes it to sRGB.
/// - `surface_format` is the canvas's own storage format (the same without the sRGB suffix);
///   the host configures the surface with it and lists `format` as its view format.
/// - `alpha_mode` is `Opaque` (the canvas covers what is behind it; alpha is ignored when the
///   page composites it) or, for a canvas with `transparent: true`, `PreMultiplied` (the page
///   shows through; colours must then be premultiplied by their alpha).
///
/// THE BLENDING CONVENTION, which every layer follows so that layers from independent crates
/// compose: a layer writes LINEAR colour, PREMULTIPLIED by its alpha, into a view of `format`
/// (never sRGB-encoding in its own shader: the view encodes on write and decodes for blending),
/// with `wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING` (or `REPLACE` where it is opaque), in
/// render passes that LOAD the target (`LoadOp::Load`): the host has cleared it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasTarget {
    /// The format of the frame's view and of the pipelines that draw into it (sRGB).
    pub format: wgpu::TextureFormat,
    /// The canvas's storage format, as the surface is configured.
    pub surface_format: wgpu::TextureFormat,
    /// How the page composites the canvas.
    pub alpha_mode: wgpu::CompositeAlphaMode,
}

impl CanvasTarget {
    /// The target of a texture that is NOT a canvas surface (Not in C#): a texture the
    /// application owns and draws into with no canvas - a program with no window, or a drawing
    /// kept in a texture of its own. `format` is the format of the views drawn into (and of the
    /// pipelines' colour target); `surface_format` is the same format (there is no surface: the
    /// texture is stored in it), and `alpha_mode` is `PreMultiplied` (the texture keeps the alpha
    /// the layers write, premultiplied, as a transparent canvas's does). The blending convention
    /// is unchanged: linear premultiplied colour, passes that load the view - so the application
    /// clears the texture first, as the host clears a canvas.
    pub fn offscreen(format: wgpu::TextureFormat) -> CanvasTarget {
        CanvasTarget { format, surface_format: format, alpha_mode: wgpu::CompositeAlphaMode::PreMultiplied }
    }
}

/// One frame to draw, the same for every layer of the canvas. The host has already recorded the
/// clear of the target (to the canvas's clear colour) into `encoder`; each layer, in order,
/// records render passes that LOAD `view` and draw over what is there; then the host submits the
/// encoder once and presents the texture.
///
/// The canvas host makes the frame; a layer reads its fields (they are public) but cannot build
/// one with a struct literal (`#[non_exhaustive]`: the host may add fields - as it did for
/// [`timeline`](CanvasFrame::timeline) - without breaking any layer). A frame needs a canvas's
/// surface anyway; code shared with a program that has no canvas takes the frame's parts
/// instead (see [`CanvasTarget::offscreen`]).
#[non_exhaustive]
pub struct CanvasFrame<'a> {
    /// The context the surface belongs to (device and queue).
    pub context: &'a GpuContext,
    /// The canvas's surface.
    pub surface: &'a wgpu::Surface<'static>,
    /// The surface's configuration, as the host applied it.
    pub config: &'a wgpu::SurfaceConfiguration,
    /// The formats and alpha mode every renderer of this canvas draws with.
    pub target: CanvasTarget,
    /// The texture the layers draw into: this frame's surface texture, or - on a transparent
    /// canvas - the host's own texture of the same size and format, which the host writes onto
    /// the surface after the last layer (see `WebGpuCanvas`).
    pub texture: &'a wgpu::Texture,
    /// The view of this frame's texture in `target.format`: render into it.
    pub view: &'a wgpu::TextureView,
    /// The frame's command encoder, shared by every layer of the canvas.
    pub encoder: &'a mut wgpu::CommandEncoder,
    /// Timing and size, from the canvas's one clock.
    pub info: FrameInfo,
    /// The clock's named points in time, as they were when the frame began.
    pub points: &'a TimePoints,
    /// How the clock stood to the platform's shared timeline in this frame - the timeline's time
    /// (on which sound plays), its state, and whether the clock follows or controls it (Not in
    /// C#); None while no clock provider is registered.
    pub timeline: Option<FrameTimeline>,
    /// The colour the host cleared this frame's texture to before the first layer (linear,
    /// premultiplied - `WebGpuCanvas`'s `clear_color`, or its default: opaque black, transparent
    /// black on a transparent canvas). With `target.alpha_mode` it tells a layer what lies under
    /// what it draws where no lower layer drew (Not in C#).
    pub clear_color: wgpu::Color,
}

impl CanvasFrame<'_> {
    /// The named point's time on the clock; None for a name the clock does not define.
    pub fn point_time(&self, name: &str) -> Option<f64> {
        self.points.time(name)
    }

    /// Clock seconds since the named point (negative before it); None for an undefined name.
    pub fn since_point(&self, name: &str) -> Option<f64> {
        self.points.since(name, self.info.time)
    }

    /// True when this frame's time is at or past the named point (false for an undefined name).
    pub fn point_reached(&self, name: &str) -> bool {
        self.points.reached(name, self.info.time)
    }

    /// True in the ONE frame whose step of the clock reaches the named point (from the previous
    /// frame's time, exclusive, to this frame's, inclusive); false for an undefined name. Every
    /// layer sees it in the same frame.
    pub fn point_crossed(&self, name: &str) -> bool {
        self.points.crossed(name, self.info.previous_time, self.info.time)
    }

    /// The sound at this frame's time on the shared timeline, as the registered sound provider
    /// analyses it - waveform, spectrum, loudness and beat, as plain numbers, so that a
    /// visualizer needs no sound library (Not in C#). None when no sound provider or no clock
    /// provider is registered (there is then no timeline time to ask about), or when the
    /// provider has nothing for that time. To look slightly ahead, ask the provider
    /// (`timeline::audio_provider()`) for `frame.timeline` time plus the lead.
    pub fn audio_analysis(&self, request: &AnalysisRequest) -> Option<AudioAnalysis> {
        let time = self.timeline?.time;
        timeline::audio_provider()?.analysis(time, request)
    }
}

/// Why a canvas did not become a drawable surface. The host stops drawing that canvas and hands
/// this to [`CanvasRenderer::surface_failed`].
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceFailure {
    /// The canvas could not be made a `wgpu` surface (wgpu's reason).
    CreateSurface(String),
    /// The adapter of the context cannot present to this canvas.
    NotPresentable,
}

impl fmt::Display for SurfaceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurfaceFailure::CreateSurface(reason) => write!(f, "The canvas could not be made a WebGPU surface ({reason}). Make sure the GpuContext handed to WebGpuCanvas was requested in this page (GpuContext::request) and not in another window."),
            SurfaceFailure::NotPresentable => write!(f, "The WebGPU adapter cannot present to this canvas. Request the GpuContext again (GpuContext::request) and hand the new one to WebGpuCanvas."),
        }
    }
}

impl std::error::Error for SurfaceFailure {}

/// Drawing code for a canvas: one LAYER of it ([`CanvasLayers`](crate::CanvasLayers)). The host
/// calls, in this order: `prepare` once, before the layer's first frame on a configured surface;
/// `resize` after `prepare` and whenever the surface's size changes; `render` once per animation
/// frame; `input` with every pointer, wheel and key event on the canvas; and, for a key press,
/// `claims_key` first. Only `render` must be written. Nothing assumes a layer is alone: it draws over the layers below it (see
/// [`CanvasTarget`] for the blending convention) and never clears the target.
pub trait CanvasRenderer {
    /// Creates what the renderer needs (pipelines, buffers) for this target (`target.format` is
    /// the format of its pipelines' colour target).
    fn prepare(&mut self, _context: &GpuContext, _target: &CanvasTarget) {}

    /// The surface now has this size in device pixels (also called once after `prepare`).
    fn resize(&mut self, _context: &GpuContext, _width: u32, _height: u32) {}

    /// Records this frame's drawing into `frame.encoder` (render passes that load `frame.view`).
    /// It may also submit work of its own on the queue; that runs before the frame's encoder.
    fn render(&mut self, frame: &mut CanvasFrame<'_>);

    /// One input event on the canvas.
    fn input(&mut self, _input: &CanvasInput) {}

    /// Whether this layer CLAIMS a key press, by its PHYSICAL code ("KeyW", "Tab", "PageDown";
    /// the `code` of [`CanvasInput::KeyDown`]) and the modifiers held (Not in C#). The host asks
    /// the layers, bottom first, as each key goes down on the focused canvas - before the press
    /// reaches any layer's `input` - and when one claims it, the canvas keeps the press from the
    /// page (the browser's default action is prevented: no scrolling, no focus move, no find
    /// bar). Every layer still gets the `KeyDown` as before; a claim only decides what the
    /// BROWSER does with the press. Several layers may claim keys; the answer may change at any
    /// time (it is asked anew for every press, auto-repeats included). By default a layer claims
    /// nothing, and while no layer claims a key the canvas keeps only its own keys from the page
    /// (the arrow keys and the space bar). Answer from a [`KeyClaims`](crate::KeyClaims), which
    /// leaves the browser's shortcuts alone: `self.claims.claims(code, modifiers)`. Keep it quick
    /// and do not draw from it.
    fn claims_key(&mut self, _code: &str, _modifiers: ModifierKeys) -> bool {
        false
    }

    /// Whether this layer CLAIMS a turn of the wheel at (`x`, `y`) - CSS pixels from the canvas's
    /// top left - with the modifiers held (Not in C#). The host asks the layers, bottom first, as
    /// each wheel event arrives - before it reaches any layer's `input` - and when one claims it,
    /// the canvas keeps the turn from the page (the browser's default action is prevented: the
    /// page does not scroll, and Ctrl + wheel does not zoom it). Every layer still gets the
    /// `Wheel` as before; a claim only decides what the BROWSER does with it. The DEFAULT CLAIMS
    /// EVERY TURN (true), which is what the canvas always did: a layer that leaves the wheel to
    /// the page where it does not use it (a plot inside a long page, outside its plot area)
    /// answers false there. A busy layer (one drawing at that moment) counts as claiming. Keep it
    /// quick and do not draw from it.
    fn claims_wheel(&mut self, _x: f64, _y: f64, _modifiers: ModifierKeys) -> bool {
        true
    }

    /// The canvas did not become a drawable surface and nothing will be drawn into it. By
    /// default the reason (which says what to do) is written to the browser's console as an
    /// error; a renderer may show it on the page instead.
    fn surface_failed(&mut self, failure: &SurfaceFailure) {
        web_sys::console::error_1(&failure.to_string().into());
    }
}

/// A shared handle to a renderer, as the canvas host component takes it. Two handles compare
/// equal when they are the same renderer, so a page that keeps its handle (for example in
/// `use_hook`) does not restart the canvas when it renders again.
#[derive(Clone)]
pub struct RendererHandle {
    inner: Rc<RefCell<dyn CanvasRenderer>>,
}

impl RendererHandle {
    /// Wraps a renderer.
    pub fn new(renderer: impl CanvasRenderer + 'static) -> RendererHandle {
        RendererHandle { inner: Rc::new(RefCell::new(renderer)) }
    }

    /// Runs `f` with the renderer; does nothing if the renderer is busy (an input event that
    /// arrives while it renders).
    pub(crate) fn with<R>(&self, f: impl FnOnce(&mut dyn CanvasRenderer) -> R) -> Option<R> {
        let mut renderer = self.inner.try_borrow_mut().ok()?;
        Some(f(&mut *renderer))
    }
}

impl fmt::Debug for RendererHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RendererHandle({:p})", Rc::as_ptr(&self.inner) as *const ())
    }
}

impl PartialEq for RendererHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

#[cfg(test)]
mod tests {
    use super::{CanvasFrame, CanvasRenderer, CanvasTarget, FrameInfo, RendererHandle, SurfaceFailure};
    use crate::input::{CanvasInput, KeyClaims, ModifierKeys};

    struct Counting {
        inputs: usize,
    }

    impl CanvasRenderer for Counting {
        fn render(&mut self, _frame: &mut CanvasFrame<'_>) {}

        fn input(&mut self, _input: &CanvasInput) {
            self.inputs += 1;
        }
    }

    #[test]
    fn a_handle_equals_its_clones_only() {
        let first = RendererHandle::new(Counting { inputs: 0 });
        let second = RendererHandle::new(Counting { inputs: 0 });
        assert!(first == first.clone());
        assert!(first != second);
    }

    #[test]
    fn a_busy_renderer_is_skipped() {
        let handle = RendererHandle::new(Counting { inputs: 0 });
        let inner = handle.clone();
        let nested = handle.with(|_| inner.with(|r| r.input(&CanvasInput::KeyDown { key: "a".to_string(), code: "KeyA".to_string(), repeat: false, modifiers: ModifierKeys::NONE })));
        assert_eq!(nested, Some(None));
        assert_eq!(handle.with(|r| r.input(&CanvasInput::KeyUp { key: "a".to_string(), code: "KeyA".to_string(), modifiers: ModifierKeys::NONE })), Some(()));
    }

    struct Claiming {
        claims: KeyClaims,
    }

    impl CanvasRenderer for Claiming {
        fn render(&mut self, _frame: &mut CanvasFrame<'_>) {}

        fn claims_key(&mut self, code: &str, modifiers: ModifierKeys) -> bool {
            self.claims.claims(code, modifiers)
        }
    }

    #[test]
    fn a_layer_claims_no_key_unless_it_says_so() {
        //Arrange
        let plain = RendererHandle::new(Counting { inputs: 0 });
        let claiming = RendererHandle::new(Claiming { claims: KeyClaims::of(["Tab"]) });
        //Act + Assert
        assert_eq!(plain.with(|r| r.claims_key("Tab", ModifierKeys::NONE)), Some(false), "the default claims nothing");
        assert_eq!(claiming.with(|r| r.claims_key("Tab", ModifierKeys::NONE)), Some(true));
        assert_eq!(claiming.with(|r| r.claims_key("Tab", ModifierKeys { ctrl: true, ..ModifierKeys::NONE })), Some(false), "a browser shortcut");
    }

    #[test]
    fn an_offscreen_target_draws_in_its_format_and_keeps_premultiplied_alpha() {
        //Act
        let srgb = CanvasTarget::offscreen(wgpu::TextureFormat::Rgba8UnormSrgb);
        let float = CanvasTarget::offscreen(wgpu::TextureFormat::Rgba16Float);
        //Assert
        assert_eq!(srgb, CanvasTarget { format: wgpu::TextureFormat::Rgba8UnormSrgb, surface_format: wgpu::TextureFormat::Rgba8UnormSrgb, alpha_mode: wgpu::CompositeAlphaMode::PreMultiplied });
        assert_eq!((float.format, float.surface_format), (wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Rgba16Float));
        assert_ne!(srgb, CanvasTarget::offscreen(wgpu::TextureFormat::Bgra8UnormSrgb), "a layer is prepared again for another format");
    }

    #[test]
    fn surface_failures_say_what_to_do() {
        assert!(SurfaceFailure::CreateSurface("no context".to_string()).to_string().contains("(no context)"));
        assert!(SurfaceFailure::NotPresentable.to_string().contains("Request the GpuContext again"));
    }

    #[test]
    fn the_surface_ratio_is_the_pixel_ratio_times_the_surface_scale() {
        //Arrange: a 5000 x 3000 canvas at ratio 2 whose surface was made smaller to 8192 x 4915
        let plain = FrameInfo { number: 1, time: 0.0, delta: 0.0, previous_time: None, width: 776, height: 436, pixel_ratio: 2.0, css_width: 388.0, css_height: 218.0, surface_scale: 1.0, timestamp_ms: 0.0 };
        let cut = FrameInfo { width: 8192, height: 4915, css_width: 5000.0, css_height: 3000.0, surface_scale: 0.8192, ..plain };
        //Act + Assert
        assert_eq!(plain.surface_ratio(), 2.0);
        assert!((cut.surface_ratio() - 1.6384).abs() < 1e-12);
        assert!((f64::from(cut.width) / cut.css_width - cut.surface_ratio()).abs() < 1e-3);
        assert!((f64::from(cut.height) / cut.css_height - cut.surface_ratio()).abs() < 1e-3, "the same on both axes");
    }
}

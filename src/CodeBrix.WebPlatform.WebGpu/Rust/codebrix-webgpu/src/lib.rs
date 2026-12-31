//! # codebrix-webgpu
//!
//! What every CodeBrix.WebPlatform frontend that draws with WebGPU needs, and nothing particular
//! to one application: the WebGPU context, ONE canvas host component with its frame loop and
//! input, the "WebGPU is not available" result and message, the boundary that leaves a part of the
//! page out (or shows a fallback) where WebGPU is not available, and the maths types.
//!
//! - [`GpuContext`] owns (or shares) the `wgpu` instance, adapter, device and queue.
//!   [`GpuContext::request`] asks the browser for them once; its error, [`GpuUnavailable`], is
//!   the "WebGPU is not available in this browser" result, which [`WebGpuUnavailable`] shows.
//! - [`WebGpuBoundary`] is the switch between "WebGPU works" and "it does not": its children are
//!   made only where WebGPU works (they read the context with [`use_gpu`]); elsewhere it shows its
//!   `fallback` (given the reason), or nothing when it has none; and while the browser has not
//!   answered yet, its `pending` element, or nothing. Every boundary of a page shares
//!   one request to the browser and one device; [`set_page_gpu_options`] ([`PageGpuOptions`])
//!   says how that request asks (a power preference, features, limits), once per page.
//!   [`HiddenPage`] says what becomes of the device while the browser keeps a page that was left.
//! - [`WebGpuPending`] is the standard text for "the browser has not answered yet" ([`GpuPending`] has
//!   its words), in a boundary's `pending` or anywhere an application asks about WebGPU itself: what a
//!   search engine reads in the area of a page that is prepared as HTML.
//! - [`GpuContext`] installs the device's ONE uncaptured-error handler (once per device, however many
//!   contexts wrap it) and hands the errors to any number of readers
//!   ([`GpuContext::subscribe_errors`], [`GpuErrorSubscription`]: every reader sees every error).
//! - [`GpuOwned`] holds a texture, a buffer or a query set and frees its memory on the graphics card
//!   when the last holder is dropped, which a plain `wgpu` object in a browser does not.
//! - [`WebGpuCanvas`] is the canvas host component: it makes its canvas a `wgpu` surface, keeps
//!   the surface at the canvas's size in device pixels, and once per animation frame
//!   ([`FrameLoop`]) clears it and lets its LAYERS draw over each other ([`CanvasLayers`], an
//!   ordered list of [`CanvasRenderer`]s the application puts together - for example a 3D scene
//!   and a 2D animation over it, from crates that know nothing of each other), with ONE command
//!   encoder and the time of ONE clock ([`CanvasClock`]: pause, resume, speed, seek, and named
//!   points in time, [`TimePoints`]; it follows the platform's shared [`timeline`] when a clock
//!   provider is registered there, one clock may control it, and named points can start sounds
//!   through a registered sound provider). It hands pointer, wheel and key input to the layers
//!   ([`CanvasInput`]), and keeps from the page the keys a layer claims ([`KeyClaims`],
//!   [`CanvasRenderer::claims_key`]). The surface's format, alpha mode and colour encoding are decided by the
//!   host alone ([`CanvasTarget`], which also states the blending convention).
//! - [`math`] is the `glam` crate under its own names (`Vec3`, `Mat4`, `Quat`, ...).
//! - [`decode_png`], [`decode_jpeg`] and [`decode_image`] turn the bytes of a PNG or JPEG file
//!   into a [`DecodedImage`]: tightly packed 8-bit RGBA, red first, straight alpha, rows top to
//!   bottom, the values as stored (the caller says sRGB colour or linear data) - the one pixel
//!   form the Graphics and Animation crates take. They are separate functions so that an
//!   application carries only the decoders it calls.
//! - [`text`] is the shared text facility: fonts from bytes ([`text::Font`]; never a system font,
//!   no fallback font), shaping ([`text::shape_text`]), measuring ([`text::measure_text`]), glyph
//!   outlines, coverage rasterising and a glyph atlas whose [`text::GlyphAtlas::layout_text`] turns
//!   a string at a size into textured quads and metrics - separate functions, so that an
//!   application carries only the parts it calls.
//!
//! LOW-LEVEL `wgpu` STAYS AVAILABLE: the context hands out the device and queue, every frame
//! hands the renderer the surface and its texture, and the crate re-exports [`wgpu`] and
//! [`glam`] themselves, so a frontend uses exactly the versions this crate was built with.
//!
//! WebGPU only: there is no WebGL fallback. There is no JavaScript in this crate: the canvas
//! element comes from Dioxus's `onmounted`, the animation frames from `requestAnimationFrame`
//! through web-sys with a wasm-bindgen `Closure`, and the input from Dioxus's own event
//! handlers. The crate never talks to the application's backend.
//!
//! ```ignore
//! use codebrix_webgpu::{wgpu, CanvasClock, CanvasFrame, CanvasLayers, CanvasRenderer, GpuContext, RendererHandle, WebGpuCanvas, WebGpuUnavailable};
//! use dioxus::prelude::*;
//!
//! struct Shape;
//!
//! impl CanvasRenderer for Shape {
//!     fn render(&mut self, frame: &mut CanvasFrame<'_>) {
//!         let mut pass = frame.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
//!             color_attachments: &[Some(wgpu::RenderPassColorAttachment {
//!                 view: frame.view,
//!                 depth_slice: None,
//!                 resolve_target: None,
//!                 // Layers load: the host has cleared the target.
//!                 ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
//!             })],
//!             ..Default::default()
//!         });
//!         // ... set the pipeline (made in `prepare` for frame.target.format), draw ...
//!     }
//! }
//!
//! #[component]
//! fn Page() -> Element {
//!     let gpu = use_resource(GpuContext::request);
//!     let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(Shape)));
//!     let clock = use_hook(CanvasClock::new);
//!     let state = gpu.read();
//!     match &*state {
//!         None => rsx! { p { "Asking the browser for a WebGPU adapter..." } },
//!         Some(Err(reason)) => rsx! { WebGpuUnavailable { reason: reason.clone() } },
//!         Some(Ok(context)) => rsx! { WebGpuCanvas { context: context.clone(), layers, clock, class: "w-full aspect-video" } },
//!     }
//! }
//! ```

mod asking;
mod boundary;
mod canvas;
mod clock;
mod context;
mod drag;
mod errors;
mod frame_loop;
mod gpu_memory;
mod idle;
mod images;
mod input;
mod layer_time;
mod layers;
pub mod math;
mod page_compose;
mod page_life;
mod pending;
mod renderer;
mod sizing;
mod sound_cues;
mod taps;
#[cfg(test)]
mod test_page;
pub mod text;
mod time_points;
mod unavailable;

pub use boundary::{set_page_gpu_options, use_gpu, PageGpuOptions, WebGpuBoundary};
pub use canvas::WebGpuCanvas;
pub use clock::{CanvasClock, FrameTimeline, DEFAULT_SOUND_LEAD};
pub use context::{GpuContext, GpuUnavailable};
pub use errors::{GpuError, GpuErrorKind, GpuErrorSubscription};
pub use frame_loop::FrameLoop;
pub use gpu_memory::{GpuMemory, GpuOwned};
pub use images::{decode_image, decode_jpeg, decode_png, DecodedImage, MAX_IMAGE_DIMENSION};
pub use input::{CanvasInput, KeyClaims, ModifierKeys, PointerButton, PointerButtons, PointerKind};
pub use layers::CanvasLayers;
pub use page_life::HiddenPage;
pub use pending::{GpuPending, WebGpuPending};
pub use renderer::{CanvasFrame, CanvasRenderer, CanvasTarget, FrameInfo, RendererHandle, SurfaceFailure};
pub use taps::TapOptions;
pub use time_points::TimePoints;
pub use unavailable::WebGpuUnavailable;

/// The platform's shared timeline (the `timeline` module of its browser-free crate, the same
/// module as `codebrix_webplatform::timeline`): the clock and sound provider traits and their
/// registry. A [`CanvasClock`] follows a registered clock provider, and plays sounds and reads
/// their analysis through a registered sound provider; with nothing registered it runs on frame
/// time.
pub use codebrix_webplatform_types::timeline;
/// The plain numbers a layer asks a registered sound provider for and gets back
/// ([`CanvasFrame::audio_analysis`]).
pub use codebrix_webplatform_types::timeline::{AnalysisRequest, AudioAnalysis};

/// The `glam` crate this crate was built with (vectors, matrices, quaternions); the same types
/// are in [`math`].
pub use glam;
/// The `wgpu` crate this crate was built with: the whole low-level WebGPU API.
pub use wgpu;

//! The test frontend of the real-materialize tests: it names the first-party crate
//! codebrix-webgpu and uses its public API (the context, the canvas host with two layers and one
//! clock with a named point in time, renderers that draw with wgpu directly, the input, the "not
//! available" message, the frame loop and the maths; a layer with a time scale of its own, the tap
//! count and its options, a redraw request on a canvas that idles while paused, a decorative
//! canvas, and the target of a texture that is not a canvas; and the platform's shared timeline:
//! a clock provider written against `codebrix_webplatform::timeline` registered through
//! `codebrix_webgpu::timeline` - the same module, so one registry -, a clock that controls it and
//! one that follows it, sounds at named points, and a layer reading the frame's timeline and the
//! sound analysis), so that
//! `cargo check --offline --target wasm32-unknown-unknown` proves a frontend can build with it
//! from the materialized vendor folder alone. It is compiled, never run.

use codebrix_webgpu::math::{Mat4, Quat, Vec3};
use codebrix_webgpu::{
    wgpu, CanvasClock, CanvasFrame, CanvasInput, CanvasLayers, CanvasRenderer, CanvasTarget, FrameLoop, GpuContext, GpuUnavailable, RendererHandle, SurfaceFailure,
    TapOptions, WebGpuCanvas, WebGpuUnavailable,
};
use codebrix_webgpu::{AnalysisRequest, AudioAnalysis, FrameTimeline, DEFAULT_SOUND_LEAD};
use dioxus::prelude::*;
use std::rc::Rc;

/// A layer that keeps a model matrix turning with the clock and records a pass over the target.
struct Spinner {
    format: Option<wgpu::TextureFormat>,
    model: Mat4,
    shown: bool,
}

impl CanvasRenderer for Spinner {
    fn prepare(&mut self, _context: &GpuContext, target: &CanvasTarget) {
        self.format = Some(target.format);
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        self.model = Mat4::from_translation(Vec3::new(0.0, 0.0, -2.0)) * Mat4::from_quat(Quat::from_rotation_z(frame.info.time as f32));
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
        let _ = (red, self.format, point);
    }

    fn input(&mut self, input: &CanvasInput) {
        match input {
            CanvasInput::KeyDown { key } if key == "r" => self.shown = false,
            // A double-click or a double tap.
            CanvasInput::PointerDown { tap_count: 2, .. } => self.shown = !self.shown,
            _ => {}
        }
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
        let bottom = RendererHandle::new(Spinner { format: None, model: Mat4::IDENTITY, shown: false });
        let top = RendererHandle::new(Spinner { format: None, model: Mat4::IDENTITY, shown: false });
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
    let ornament = use_hook(|| CanvasLayers::single(RendererHandle::new(Spinner { format: Some(offscreen.format), model: Mat4::IDENTITY, shown: true })));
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
    }
}

/// The frame loop on its own (an application may run one without a canvas).
fn run_and_stop_a_frame_loop() {
    let frame_loop = FrameLoop::start(|_time| {});
    frame_loop.stop();
}

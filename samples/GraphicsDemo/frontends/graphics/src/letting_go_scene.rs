//! "Letting go" (`?scene=letting-go`): what stays on the graphics card after a scene has gone. The
//! scene is made to hold a KNOWN amount of memory - a model lit by a sun whose shadow is drawn in
//! four cascades of 4096 x 4096 texels (256 MB), through a 4-sample canvas target - so that a
//! reading of the card's memory shows at once whether it came back. A bare canvas (one layer that
//! draws nothing, a few lines of text around it) shows what a canvas alone leaves behind.
//!
//! The buttons enter and leave the scene. For a measurement the page RUNS ITSELF, so that nothing
//! outside it has to press anything: `&measure=` in the address chooses one of [`Measure`], and
//! every step is written to the browser's console as `letting-go: <milliseconds> <step>` (and
//! shown on the page), to be laid beside a reading of the card's memory over the same time. This
//! sample's MAINTAINER-README.txt (THE MEMORY ON THE CARD) says how to read it.

use std::cell::Cell;

use codebrix_webgpu::{CanvasClock, CanvasFrame, CanvasLayers, CanvasRenderer, CanvasTarget, GpuContext, RendererHandle, WebGpuCanvas};
use codebrix_webgpu_graphics::{Camera, CanvasFrameTarget, CanvasFrameTargetOptions, GltfLoadOptions, GltfModelSet, GraphicsContext, GraphicsException, ModelInstance, ModelLoadOptions, ModelRenderer, OrbitCamera, OrbitController, PlayOptions, SceneLighting, ShadowMapSize, SkyboxRenderer, SunShadowSettings};
use codebrix_webplatform::browser::sleep_ms;
use dioxus::prelude::*;
use web_sys::wasm_bindgen::{JsCast, JsValue};

use crate::model_files::{self, ModelFileRequest, ModelFiles};

/// The name of the scene in the address (`?scene=letting-go`).
pub const SCENE: &str = "letting-go";
/// How long a measured scene is shown, and how long the page waits after it, in milliseconds.
const SHOWN_MS: i32 = 4000;
const GONE_MS: i32 = 5000;
/// The page loads of `measure=loads`, and the visits of `measure=inside` and `measure=canvas`.
const LOADS: u32 = 5;
const VISITS: u32 = 4;

/// What a page that runs itself does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Measure {
    /// `measure=loads`: the scene is shown, then the page loads itself again as a NEW page, several
    /// times over, and ends at the site's own page, which draws nothing: does a page that was left
    /// by a full page load keep its memory?
    Loads,
    /// `measure=back`: the scene is shown, the page loads another one that draws nothing, and that
    /// one goes BACK: does the first page come back with a picture?
    Back,
    /// `measure=inside`: the scene is entered and left several times and the page stays: does what
    /// a scene's renderers held come back when the scene has gone?
    Inside,
    /// `measure=canvas`: the same with the bare canvas: does a canvas alone come back?
    Canvas,
}

/// A value of the page's address (`?name=value`).
fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    search.trim_start_matches('?').split('&').filter_map(|pair| pair.split_once('=')).find(|(key, _)| *key == name).map(|(_, value)| value.to_string())
}

/// Which measurement the address asks for, and the step it is at (from 1).
fn asked() -> Option<(Measure, u32)> {
    let measure = match query("measure")?.as_str() {
        "loads" => Measure::Loads,
        "back" => Measure::Back,
        "inside" => Measure::Inside,
        "canvas" => Measure::Canvas,
        _ => return None,
    };
    Some((measure, query("step").and_then(|step| step.parse().ok()).unwrap_or(1)))
}

/// Writes a step to the console (with the wall clock, to lay beside a reading of the card) and
/// onto the page.
fn say(mut steps: Signal<Vec<String>>, step: impl Into<String>) {
    let line = format!("letting-go: {:.0} {}", web_sys::js_sys::Date::now(), step.into());
    web_sys::console::log_1(&line.as_str().into());
    steps.write().push(line);
}

/// Asks the browser's garbage collector to run where the browser was started with it exposed
/// (`--js-flags=--expose-gc`): what stays afterwards is held by something. False where it is not.
fn collect_garbage() -> bool {
    let Some(collect) = web_sys::window().and_then(|window| web_sys::js_sys::Reflect::get(&window, &JsValue::from_str("gc")).ok()).and_then(|gc| gc.dyn_into::<web_sys::js_sys::Function>().ok()) else {
        return false;
    };
    collect.call0(&JsValue::NULL).is_ok()
}

/// Opens an address as a NEW page (a full page load).
fn open(address: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href(address);
    }
}

/// Which of the two scenes is shown, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Nothing,
    Scene,
    Canvas,
}

/// The two scenes, their buttons, and the page that runs itself.
#[component]
pub fn LettingGoScene(context: GpuContext) -> Element {
    let mut shown = use_signal(|| Shown::Nothing);
    let steps = use_signal(Vec::<String>::new);
    let frames = use_signal(|| 0u64);
    let errors = use_signal(Vec::<String>::new);
    let files = use_resource(|| async {
        model_files::fetch(&[ModelFileRequest { name: "character-archer".to_string(), file: "kenney-mini-forest/character-archer.glb".to_string(), pack: "kenney-mini-forest".to_string() }]).await
    });
    let page = Page { shown, steps, frames, errors };
    let measured = context.clone();
    use_future(move || run_itself(page, measured.clone()));
    let button = "rounded-md bg-slate-800 px-3 py-1.5 text-sm text-slate-100 ring-1 ring-white/10 hover:bg-slate-700";
    let files = files.read();
    let class = "aspect-video w-full touch-none select-none rounded-lg ring-1 ring-white/10";
    rsx! {
        match (shown(), &*files) {
            (Shown::Scene, Some(Ok(files))) => rsx! { HeavyScene { context: context.clone(), files: files.clone(), frames, errors, class } },
            (Shown::Scene, Some(Err(error))) => rsx! { p { class: "text-red-300", "{error}" } },
            (Shown::Scene, None) => rsx! { p { "Fetching the model..." } },
            (Shown::Canvas, _) => rsx! { BareCanvas { context: context.clone(), frames, class } },
            (Shown::Nothing, _) => rsx! { p { id: "letting-go-nothing", class: "text-slate-300", "No scene is shown." } },
        }
        div { class: "flex flex-wrap gap-3",
            button { id: "letting-go-scene", class: button, onclick: move |_| shown.set(Shown::Scene), "Enter the scene" }
            button { id: "letting-go-canvas", class: button, onclick: move |_| shown.set(Shown::Canvas), "Enter the bare canvas" }
            button { id: "letting-go-leave", class: button, onclick: move |_| shown.set(Shown::Nothing), "Leave" }
        }
        div { class: "rounded-lg bg-slate-900 p-4 text-sm text-slate-300 ring-1 ring-white/10",
            p { "Frames drawn: " span { id: "letting-go-frames", class: "font-mono text-white", "{frames}" } "; errors: " span { id: "letting-go-error-count", class: "font-mono text-white", "{errors.read().len()}" } }
            for error in errors.read().iter() {
                p { class: "font-mono text-red-300", "{error}" }
            }
            p { class: "mt-2 text-slate-400", "The scene holds about 256 MB of shadow maps besides its canvas buffers. Leave it and read the memory of the graphics card: it should come back at once." }
            ul { id: "letting-go-steps", class: "mt-2 font-mono text-xs",
                for (index, step) in steps.read().iter().enumerate() {
                    li { key: "{index}", "{step}" }
                }
            }
        }
    }
}

/// What the page that runs itself changes and reads.
#[derive(Clone, Copy)]
struct Page {
    shown: Signal<Shown>,
    steps: Signal<Vec<String>>,
    frames: Signal<u64>,
    errors: Signal<Vec<String>>,
}

impl Page {
    fn say(&self, step: impl Into<String>) {
        say(self.steps, step);
    }

    fn show(&mut self, scene: Shown) {
        self.shown.set(scene);
    }

    fn drawn(&self) -> String {
        format!("{} frames, {} errors", self.frames.peek(), self.errors.peek().len())
    }

    /// Enters and leaves a scene several times; then asks for a garbage collection, to tell what is
    /// held from what only waits for the collector.
    async fn visit(mut self, scene: Shown, context: &GpuContext) {
        for visit in 1..=VISITS {
            self.show(scene);
            self.say(format!("visit {visit} entered"));
            sleep_ms(SHOWN_MS).await;
            self.say(format!("visit {visit}, {}: leaving", self.drawn()));
            self.show(Shown::Nothing);
            sleep_ms(GONE_MS).await;
            self.say(format!("visit {visit} has been gone a while"));
        }
        let collected = collect_garbage();
        sleep_ms(GONE_MS).await;
        // What the collector found is given back only when the device next does something.
        context.queue().submit(std::iter::empty());
        sleep_ms(GONE_MS).await;
        self.say(if collected { "after a garbage collection" } else { "no garbage collection was asked for (start the browser with --js-flags=--expose-gc)" });
        self.say("finished");
    }
}

thread_local! {
    /// True once this page has begun to run itself: what is inside a boundary may be made anew on a
    /// page that is shown again, and then goes on instead of starting over.
    static BEGUN: Cell<bool> = const { Cell::new(false) };
}

/// The page that runs itself, when the address asks for it.
async fn run_itself(mut page: Page, context: GpuContext) {
    let Some((measure, step)) = asked() else { return };
    let begun = BEGUN.with(|begun| begun.replace(true));
    match (measure, step) {
        (Measure::Inside, _) => page.visit(Shown::Scene, &context).await,
        (Measure::Canvas, _) => page.visit(Shown::Canvas, &context).await,
        (Measure::Loads, step) => {
            page.show(Shown::Scene);
            page.say(format!("load {step} entered"));
            sleep_ms(SHOWN_MS).await;
            page.say(format!("load {step}, {}: opening the next page", page.drawn()));
            if step < LOADS {
                open(&format!("?scene={SCENE}&measure=loads&step={}", step + 1));
            } else {
                page.say("finished");
                open("/");
            }
        }
        (Measure::Back, 1) => {
            page.show(Shown::Scene);
            if begun {
                page.say("shown again, and made anew");
            } else {
                page.say("the scene entered");
                sleep_ms(SHOWN_MS).await;
                page.say(format!("{}: opening another page", page.drawn()));
                open(&format!("?scene={SCENE}&measure=back&step=2"));
            }
            // From here on only a page the browser kept and shows again goes on.
            for _ in 0..2 {
                sleep_ms(SHOWN_MS).await;
                page.say(format!("shown again: {}, the device lost: {}", page.drawn(), context.is_lost()));
            }
            page.say("finished");
        }
        (Measure::Back, _) => {
            page.say("the other page");
            sleep_ms(GONE_MS).await;
            page.say("going back");
            if let Some(history) = web_sys::window().and_then(|window| window.history().ok()) {
                let _ = history.back();
            }
        }
    }
}

/// The scene with the known amount of memory, on its own canvas and clock.
#[component]
fn HeavyScene(context: GpuContext, files: ModelFiles, frames: Signal<u64>, errors: Signal<Vec<String>>, class: String) -> Element {
    let layers = use_hook(|| {
        let graphics = GraphicsContext::wrap_gpu_context(&context);
        CanvasLayers::single(RendererHandle::new(HeavyLayer { graphics, files: files.clone(), gpu: None, frames, errors }))
    });
    let clock = use_hook(CanvasClock::new);
    rsx! { WebGpuCanvas { context, layers, clock, id: "letting-go-canvas-element", label: "A model with a sharp shadow, turning.", class } }
}

/// One canvas with one layer that draws nothing, between lines of the page's own. The lines matter:
/// when all of it is left at once, Dioxus gives the elements' numbers free, and its interpreter keeps
/// each removed element until its number is used again - here the canvas, among others. So this is the
/// smallest page on which a canvas that is gone is still held.
#[component]
fn BareCanvas(context: GpuContext, frames: Signal<u64>, class: String) -> Element {
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(CountingLayer { frames })));
    rsx! {
        for line in 1..=3 {
            p { key: "above-{line}", class: "text-xs text-slate-400", "Line {line} above the canvas" }
        }
        WebGpuCanvas { context, layers, id: "letting-go-canvas-element", label: "An empty canvas.", class }
        for line in 1..=3 {
            p { key: "below-{line}", class: "text-xs text-slate-400", "Line {line} below the canvas" }
        }
    }
}

/// The layer that draws nothing: it only counts the frames.
struct CountingLayer {
    frames: Signal<u64>,
}

impl CanvasRenderer for CountingLayer {
    fn render(&mut self, _frame: &mut CanvasFrame<'_>) {
        self.frames += 1;
    }
}

/// What the heavy layer draws with.
struct Gpu {
    target: CanvasFrameTarget,
    renderer: ModelRenderer,
    skybox: SkyboxRenderer,
    instance: ModelInstance,
    controller: OrbitController,
    camera: Camera,
    lighting: SceneLighting,
}

/// Draws the archer with a sun shadow in four cascades of 4096 x 4096 texels.
struct HeavyLayer {
    graphics: GraphicsContext,
    files: ModelFiles,
    gpu: Option<Gpu>,
    frames: Signal<u64>,
    errors: Signal<Vec<String>>,
}

impl HeavyLayer {
    fn create(&self) -> Result<Gpu, String> {
        let text = |error: GraphicsException| error.to_string();
        let mut set = GltfModelSet::new();
        model_files::add_models(&mut set, &self.files, &[0], &GltfLoadOptions::default())?;
        let model = set.create_models(&self.graphics, &ModelLoadOptions::default()).map_err(text)?.into_iter().next().ok_or("The model file gave no model.")?;
        let mut instance = model.create_instance();
        instance.animation().play_named("walk", PlayOptions::default()).map_err(text)?;
        let camera = Camera::new();
        let mut controller = OrbitController::new(OrbitCamera::new());
        controller.frame_box(model.bounds_min(), model.bounds_max(), &camera, 16.0 / 9.0);
        let region = SunShadowSettings::covering(model.bounds_min() * 1.5, model.bounds_max() * 1.5);
        let lighting = SceneLighting { sun_shadows: SunShadowSettings { map_size: ShadowMapSize::Size4096, cascades: SunShadowSettings::MAX_CASCADES, ..region }, ..SceneLighting::default() };
        Ok(Gpu {
            target: self.graphics.create_canvas_frame_target(CanvasFrameTargetOptions { sample_count: 4, ..CanvasFrameTargetOptions::default() }).map_err(text)?,
            renderer: self.graphics.create_model_renderer().map_err(text)?,
            skybox: self.graphics.create_skybox_renderer().map_err(text)?,
            instance,
            controller,
            camera,
            lighting,
        })
    }

    fn draw(graphics: &GraphicsContext, gpu: &mut Gpu, frame: &mut CanvasFrame<'_>) -> Result<(), GraphicsException> {
        gpu.controller.update(frame.info.time);
        gpu.controller.apply(&mut gpu.camera);
        gpu.instance.animation().update_to(frame.info.time);
        let mut graphics_frame = graphics.begin_canvas_frame_on(frame, &mut gpu.target)?;
        let mut pass = graphics_frame.begin_render_pass(None, Some(1.0))?;
        gpu.renderer.begin(&pass, &gpu.camera, Some(&gpu.lighting))?;
        gpu.renderer.draw(&gpu.instance)?;
        gpu.renderer.end_opaque(&mut pass)?;
        gpu.skybox.draw(&mut pass, &gpu.camera, Some(&gpu.lighting))?;
        gpu.renderer.end_blended(&mut pass)
    }

    fn report(&mut self, error: String) {
        let mut errors = self.errors.write();
        if errors.len() < 20 {
            errors.push(error);
        }
    }
}

impl CanvasRenderer for HeavyLayer {
    fn prepare(&mut self, _context: &GpuContext, _target: &CanvasTarget) {
        match self.create() {
            Ok(gpu) => self.gpu = Some(gpu),
            Err(error) => self.report(error),
        }
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        if let Some(gpu) = self.gpu.as_mut() {
            if let Err(error) = HeavyLayer::draw(&self.graphics, gpu, frame) {
                self.report(error.to_string());
            }
        }
        for error in self.graphics.take_errors() {
            self.report(error.to_string());
        }
        self.frames += 1;
    }
}

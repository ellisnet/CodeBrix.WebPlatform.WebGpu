# CodeBrix.WebPlatform.WebGpu Blueprints: GPU set-up and surfaces

These recipes cover everything between a Dioxus page and the first frame a
WebGPU canvas draws: asking the browser once for the page's one device (with an
optional feature such as timestamp queries), what the page shows where the
browser has no WebGPU - the standard message, a panel of the application's own,
or nothing at all for an optional animation - and what the adapter turned out
to be. They then build up the canvas host: sizing it with classes and
describing its keys in its label, stacking several independent layers on one
canvas under one clock, adding and removing a layer while the canvas runs, a
layer that only watches input and frames, switching scenes with buttons or a
query parameter, and a second canvas of the same scene with some settings
held. The clock recipes seek it, change its speed and react to its named
points in every layer in the same frame.

The last group carries what happens in the render loop back to the page:
per-frame state written into signals, GPU errors collected every frame and
listed under the canvas, and the proof that two libraries sharing one device
both see its errors. The code comes from both frontends of the GraphicsDemo
sample, the graphics frontend and the animation frontend.

Reach for this file first when you are putting a WebGPU canvas on a page,
deciding what a visitor without WebGPU sees, or wiring a layer's per-frame
results into the page's markup.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Ask for the page's one WebGPU device with an optional feature](#ask-for-the-pages-one-webgpu-device-with-an-optional-feature)
- [Ask the browser for WebGPU once and show the standard message when it is missing](#ask-the-browser-for-webgpu-once-and-show-the-standard-message-when-it-is-missing)
- [Show the page's own panel where the browser has no WebGPU](#show-the-pages-own-panel-where-the-browser-has-no-webgpu)
- [Make a WebGPU animation optional with WebGpuBoundary and no fallback](#make-a-webgpu-animation-optional-with-webgpuboundary-and-no-fallback)
- [Show what the adapter is](#show-what-the-adapter-is)
- [Size the canvas host with classes and describe its keys in its label](#size-the-canvas-host-with-classes-and-describe-its-keys-in-its-label)
- [Put two independent layers on one canvas with one clock](#put-two-independent-layers-on-one-canvas-with-one-clock)
- [Stack source layers below and above the animation layer on one canvas](#stack-source-layers-below-and-above-the-animation-layer-on-one-canvas)
- [Add and remove a layer while the canvas runs](#add-and-remove-a-layer-while-the-canvas-runs)
- [Write a layer that draws nothing and only watches input and frames](#write-a-layer-that-draws-nothing-and-only-watches-input-and-frames)
- [Switch between several GPU scenes with buttons and a query parameter](#switch-between-several-gpu-scenes-with-buttons-and-a-query-parameter)
- [Leave a scene and get its graphics memory back](#leave-a-scene-and-get-its-graphics-memory-back)
- [Reuse one scene component for two variants with a kind enum](#reuse-one-scene-component-for-two-variants-with-a-kind-enum)
- [Show a second canvas of the same scene with some settings held](#show-a-second-canvas-of-the-same-scene-with-some-settings-held)
- [Seek the clock and change its speed from buttons](#seek-the-clock-and-change-its-speed-from-buttons)
- [React to a named point on the clock in every layer in the same frame](#react-to-a-named-point-on-the-clock-in-every-layer-in-the-same-frame)
- [Report per-frame state from a layer to the page through signals](#report-per-frame-state-from-a-layer-to-the-page-through-signals)
- [Collect GPU errors every frame and show them on the page](#collect-gpu-errors-every-frame-and-show-them-on-the-page)
- [Wrap an AnimationLayer to count GPU errors and frames into signals](#wrap-an-animationlayer-to-count-gpu-errors-and-frames-into-signals)
- [Show that two libraries on one device both see its errors](#show-that-two-libraries-on-one-device-both-see-its-errors)

## Related blueprints

- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - what a layer draws once it has the device: raw wgpu pipelines, WGSL, input, sprites, GPU text and compute
- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - the graphics library on the same canvas: meshes, cameras, models and picking
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the animation layer that sits on this canvas host and its clock
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the Cargo.toml, build program and page shell around the canvas
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Getting the device

### Ask for the page's one WebGPU device with an optional feature

**When you want this.** A page wants a GPU feature that not every adapter
has - here `timestamp-query`, for a GPU timer - and must still run where the
adapter lacks it. Every WebGPU part of the page shares one adapter request and
one device, so the way that request asks is set once, before anything asks.

**The shape.** The root component calls `set_page_gpu_options` in a `use_hook`
at its top, before the first `WebGpuBoundary` renders. `optional_features` are
asked for only where the adapter has them; a scene that needs one reads
`device().features()` to see whether it got it.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
#[component]
fn App() -> Element {
    // The platform's REST and SignalR clients, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    // How the page's one WebGPU request asks: as the default does, plus the optional feature
    // `timestamp-query` WHERE THE ADAPTER HAS IT - the GPU timer of the "More" scene measures with
    // it, and goes without where it is missing. Set before the boundary below first asks.
    use_hook(|| set_page_gpu_options(PageGpuOptions { optional_features: wgpu::Features::TIMESTAMP_QUERY, ..PageGpuOptions::default() }));
```

The imports this needs all come from the WebGpu crate, which re-exports
`wgpu`, so the frontend never names `wgpu` itself:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
use codebrix_webgpu::{set_page_gpu_options, use_gpu, wgpu, CanvasClock, CanvasLayers, GpuContext, PageGpuOptions, RendererHandle, WebGpuBoundary, WebGpuCanvas};
use dioxus::prelude::*;
```

**Watch for.**
- `required_features` that the adapter lacks give "no device", so the
  fallbacks show; use `optional_features` for anything the page can do without.
- Options set after the page has asked are used only if it has to ask again
  (after a lost device). Put the call at the top of the root component.
- Do not probe first with `wgpu::util::is_browser_webgpu_supported()`: it asks
  for an adapter itself, so the browser asks twice.

**See also.** "Ask the browser for WebGPU once and show the standard message
when it is missing", which asks without options; AGENT-README.txt, THE
codebrix-webgpu CRATE, "A PART OF THE PAGE ONLY WHERE WEBGPU WORKS:
WebGpuBoundary" (`set_page_gpu_options`, `PageGpuOptions` fields).

### Ask the browser for WebGPU once and show the standard message when it is missing

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs (a WebGpuBoundary with its own fallback panel instead)

**When you want this.** A page whose whole content is the GPU canvas, so
without WebGPU there is nothing to show but an explanation.

**The shape.** A component holds `use_resource(GpuContext::request)`: `None`
while the browser answers, `Err` with the reason, `Ok` with the context. The
error arm renders the crate's `WebGpuUnavailable` component (the title "WebGPU
is not available in this browser" and one sentence of advice; id
`webgpu-unavailable`, role alert), styled with the page's own classes. The
success arm hands the context, cloned, to the next component.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
/// Asks for the GPU once, then shows the page or the "not available" message.
#[component]
fn GpuPage() -> Element {
    let gpu = use_resource(GpuContext::request);
    let state = gpu.read();
    match &*state {
        None => rsx! { p { id: "webgpu-pending", class: "text-sm text-slate-400", "Asking the browser for a WebGPU adapter..." } },
        Some(Err(reason)) => rsx! {
            WebGpuUnavailable {
                reason: reason.clone(),
                class: "rounded-lg border border-amber-400/40 bg-amber-400/10 p-5 text-amber-100",
                heading_class: "text-lg font-semibold text-amber-200",
                text_class: "mt-2 text-sm",
            }
        },
        Some(Ok(context)) => rsx! { FontsPage { context: context.clone() } },
    }
}
```

**Watch for.**
- Do not probe with `wgpu::util::is_browser_webgpu_supported()` first: that
  asks for an adapter itself, so the browser is asked twice.
- Cloning a `GpuContext` shares the same device.
- The `None` arm is the state a page is in when it is prepared as HTML while the
  application is built, and the one it keeps in the browser until the application
  is attached to it (the request waits for that by itself). The crate's standard text for it is
  `WebGpuPending { class: ".." }`, which needs no boundary around it.
- For a part of a page that should simply not appear without WebGPU, use
  `WebGpuBoundary` instead (the "on the page" page does).

**See also.** AGENT-README.txt, "GETTING A DEVICE, AND THE "NOT AVAILABLE"
MESSAGE"; "Make a WebGPU animation optional with WebGpuBoundary and no
fallback"; "Show the page's own panel where the browser has no WebGPU".

### Show the page's own panel where the browser has no WebGPU

**Also seen in.** the animation frontend of the same sample (it shows the crate's
own `WebGpuUnavailable` message instead)

**When you want this.** Your WebGPU content should never break the page in a
browser without WebGPU, and you want to say what the visitor is missing in
your own words rather than the crate's standard message.

**The shape.** The GPU part of the page sits inside a `WebGpuBoundary`. Its
children are created only where WebGPU works; elsewhere the `fallback` closure
runs (it is handed the reason, as Dioxus's `SuspenseBoundary` fallback is).
Inside the boundary, `use_gpu()` returns the page's one `GpuContext`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
            // The scenes where WebGPU works; this page's own panel where it does not.
            WebGpuBoundary {
                fallback: |_| rsx! { NoWebGpu {} },
                Scenes {}
            }
```

The fallback is an ordinary component; this one lists what the scenes would
show and links back:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
/// What the page shows where the browser has no WebGPU: its OWN panel (the boundary's fallback),
/// not the crate's "WebGPU is not available" message - what the scenes would show, and the way
/// back. (The animation application shows the crate's message instead, and its "on the page" page
/// shows nothing: the sample has all three.)
#[component]
fn NoWebGpu() -> Element {
    rsx! {
        section { id: "graphics-fallback", class: "rounded-lg bg-slate-900 p-6 ring-1 ring-white/10",
            h2 { class: "text-lg font-semibold text-white", "These 3D scenes are drawn with WebGPU" }
            p { class: "mt-2 text-sm text-slate-300", "This browser does not offer WebGPU, so the scenes are not shown here. In a browser that does, this page shows:" }
```

Inside the boundary, a component takes the device once and passes clones down:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
#[component]
fn Scenes() -> Element {
    // The boundary's context: the page's one device.
    let context = use_gpu();
```

**Watch for.**
- `use_gpu()` panics outside a boundary.
- While the browser is still answering, the boundary shows its `pending`
  element, or nothing when it has none as here (never the fallback first); give
  the space around it a fixed size if the page must not move.
- On a page that is prepared as HTML when the application is built, that is the
  state the page is prepared in, and what a search engine reads. Give the
  boundary the standard text there: `pending: rsx! { WebGpuPending { class: ".." } }`
  (AGENT-README.txt, "WHILE THE BROWSER HAS NOT ANSWERED").
- Without a `fallback`, the boundary shows nothing at all where WebGPU is
  missing - the right choice for an optional decoration.

**See also.** "Ask the browser for WebGPU once and show the standard message
when it is missing" and "Make a WebGPU animation optional with WebGpuBoundary
and no fallback", the sample's other two answers; AGENT-README.txt, "A PART OF
THE PAGE ONLY WHERE WEBGPU WORKS: WebGpuBoundary" and "GETTING A DEVICE, AND
THE 'NOT AVAILABLE' MESSAGE" (`WebGpuUnavailable`).

### Make a WebGPU animation optional with WebGpuBoundary and no fallback

**Also seen in.** `frontends/animation/src/main.rs`, `GpuPage` (the opposite choice: a visible "not available" message through `WebGpuUnavailable`)

**When you want this.** The page is complete without the animation. Where the
browser has no WebGPU the visitor should simply see the page - no message, no
empty box, no controls that do nothing - and the page should not even fetch the
fonts the animation needs.

**The shape.** Everything that belongs to the animation goes inside
`WebGpuBoundary` with no fallback: the canvas in one boundary (inside the
positioned page surface), its buttons and counters in a second boundary
further down. Both boundaries share the page's one request to the browser for a
GPU. Inside a boundary a component gets the context with `use_gpu()` rather
than requesting it again, and only then starts its own loading (here, the font
fetch).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
            // The animation: only where WebGPU works. Elsewhere the page is simply the page.
            WebGpuBoundary {
                PageAnimation { clock: clock.clone(), hidden, error_count, frames }
            }
        }
        // The animation's controls and counters: a second boundary, sharing the first one's request.
        WebGpuBoundary {
            div { class: "flex flex-wrap items-center gap-3",
                button { id: "page-clock-toggle", class: "{button}", onclick: toggle_clock, if paused() { "Resume the clock" } else { "Pause the clock" } }
                button { id: "page-canvas-toggle", class: "{button}", onclick: move |_| hidden.set(!hidden()), if hidden() { "Show the canvas" } else { "Hide the canvas" } }
            }
```

The component inside the boundary does the loading that only makes sense
where WebGPU works, and shows nothing while it loads:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
/// Inside the boundary: fetches the fonts from the backend (only where WebGPU works), then shows
/// the canvas. Nothing shows while they load.
#[component]
fn PageAnimation(clock: CanvasClock, hidden: Signal<bool>, error_count: Signal<usize>, frames: Signal<u64>) -> Element {
    let loaded = use_resource(crate::load_fonts);
    let state = loaded.read();
    match &*state {
        None => rsx! {},
        Some(Err(reason)) => rsx! { p { id: "fonts-failed", class: "absolute bottom-16 left-12 rounded-lg border border-red-400/40 bg-red-400/10 p-5 text-red-900", "{reason}" } },
        Some(Ok(fonts)) => rsx! { PageCanvas { clock: clock.clone(), hidden, error_count, frames, fonts: fonts.clone() } },
    }
}
```

The clock is made outside the boundaries (`use_hook(CanvasClock::new)` in the
page component) and handed in, so the pause button in the second boundary and
the canvas in the first drive the same clock; `clock.toggle()` returns the new
paused state, which the button keeps in a signal:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
    let clock = use_hook(CanvasClock::new);
    let error_count = use_signal(|| 0usize);
    let frames = use_signal(|| 0u64);
    let mut hidden = use_signal(|| false);
    let mut paused = use_signal(|| false);
    let toggle_clock = {
        let clock = clock.clone();
        move |_| paused.set(clock.toggle())
    };
```

**Watch for.** The loading inside the boundary reuses the same `load_fonts`
function the main demo page uses (`crate::load_fonts`), so the fonts come from
the backend in both places.

**See also.** "Show the page's own panel where the browser has no WebGPU";
"Register fonts from backend bytes in one FontRegistry" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Float an animation on the web
page through a frameless transparent canvas" in
BLUEPRINTS-Animation-WipesBlendsAndLooks.md.

### Show what the adapter is

**When you want this.** A diagnostics panel or bug report should say which GPU
and backend the page got.

**The shape.** `GpuContext::adapter_info()` returns wgpu's adapter info; in a
browser it says little (Chrome gives no description on purpose), so the page
handles an empty name.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    let info = context.adapter_info();
    let name = if info.name.is_empty() { "(the browser gives no description)".to_string() } else { info.name.clone() };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
            dl { id: "adapter-info", class: "grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 rounded-lg bg-slate-900 p-4 text-sm ring-1 ring-white/10",
                dt { class: "text-slate-400", "Adapter" }
                dd { id: "adapter-name", class: "text-slate-100", "{name}" }
                dt { class: "text-slate-400", "Type" }
                dd { id: "adapter-type", class: "text-slate-100", "{info.device_type:?}" }
                dt { class: "text-slate-400", "Backend" }
                dd { id: "adapter-backend", class: "text-slate-100", "{info.backend:?}" }
            }
```

**Watch for.** `device_type` "Other" means "not a fallback adapter", not an
unknown device.

## The canvas and its layers

### Size the canvas host with classes and describe its keys in its label

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics

**When you want this.** Any page with a `WebGpuCanvas`: it needs a size from
CSS, an id for tests, an accessible name and a visible focus ring, because it
takes keys.

**The shape.** The canvas sits in a container of a fixed size; the canvas's
`class` gives it the same size, `touch-none select-none`, and a
`focus-visible` outline. `layers`, the shared `clock` and a `clear_color` go in
as properties; `label` tells a screen reader what the canvas is and which keys
it takes.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    rsx! {
        div { class: "relative h-[720px] w-[1280px] ring-1 ring-white/10",
            WebGpuCanvas {
                context: context.clone(),
                layers,
                clock: clock.clone(),
                clear_color: wgpu::Color { r: 0.0065, g: 0.0070, b: 0.0123, a: 1.0 },
                id: "animation-canvas",
                label: "The animation demo's scenes. Space pauses and plays, Left and Right seek one second, Shift with Left or Right goes to the previous or next scene, Home starts again, D shows or hides the debug overlay.",
                class: "block h-[720px] w-[1280px] touch-none select-none focus-visible:outline-2 focus-visible:outline-sky-400",
            }
        }
```

**Watch for.**
- The surface follows the displayed size times `devicePixelRatio`, so the
  canvas must get its size from CSS.
- Prefer `class` to `style`: a strict Content-Security-Policy refuses inline
  style attributes.

**See also.** "Put two independent layers on one canvas with one clock";
AGENT-README.txt, "THE CANVAS HOST".

### Put two independent layers on one canvas with one clock

**When you want this.** Two pieces of drawing that know nothing of each other
(a 3D scene and titles over it, a picture and an overlay) share one canvas and
must stay in step: pausing stops both, resuming continues both from the same
time.

**The shape.** The page keeps a `CanvasClock` and a `CanvasLayers` list in
`use_hook`, each layer wrapped in a `RendererHandle` (bottom first), and hands
both to `WebGpuCanvas`. The host clears the target once, then calls every
layer's `render` with the same frame - one encoder, one view, one time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    let clock = use_hook(|| {
        let clock = CanvasClock::new();
        clock.define_point(TITLE_IN, TITLE_IN_SECONDS);
        clock
    });
    let overlay = use_hook(|| RendererHandle::new(OverlayRenderer::new(shown_at, solid)));
    let layers = use_hook(|| {
        // Bottom first: the triangle, then the overlay over it, then the read-out (it draws
        // nothing; it only reports the input and the frames' timestamps).
        let triangle = RendererHandle::new(TriangleRenderer::new(frames, view, lit_at));
        let readout = RendererHandle::new(InputReadout::new(seen, stamp));
        CanvasLayers::new(vec![triangle, overlay.clone(), readout])
    });
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
        WebGpuCanvas {
            context: context.clone(),
            layers,
            clock: clock.clone(),
            clear_color: codebrix_webgpu::wgpu::Color { r: 0.003, g: 0.004, b: 0.01, a: 1.0 },
            id: "webgpu-canvas",
            label: "A triangle drawn with WebGPU, with a translucent or solid square over it. Drag to turn the triangle, use the wheel to scale it.",
            class: "aspect-video w-full touch-none select-none rounded-lg ring-1 ring-white/10 focus-visible:outline-2 focus-visible:outline-sky-400",
        }
```

The clock's pause button only toggles the clock; both layers follow:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    let toggle_clock = {
        let clock = clock.clone();
        move |_| paused.set(clock.toggle())
    };
```

**Watch for.**
- Pass the page's clock (`clock: clock.clone()`): a canvas without one has a
  clock of its own, which the page's pause and seeks never reach.
- The canvas has no styling of its own: size it with `class`. The surface
  follows the displayed size times `devicePixelRatio`, so the canvas needs a
  size from its CSS (here `aspect-video w-full`). Prefer `class` to `style`,
  which a strict Content-Security-Policy refuses.
- `label` becomes the canvas's accessible name (`aria-label`): say what it
  shows and how to use it. `id` lets tests and page code find it.

**See also.** "Size the canvas host with classes and describe its keys in its
label"; AGENT-README.txt, THE CANVAS HOST and LAYERS AND THE CLOCK.

### Stack source layers below and above the animation layer on one canvas

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs (source_layers), simulated_pond.rs (source_layer)

**When you want this.** The 2D animation reads pictures other renderers make
in the same frame - a session drawn into a picture target, a 3D scene, a
simulated wave field - or another layer must draw over it.

**The shape.** `CanvasLayers::new` takes the layers in drawing order, each a
`RendererHandle`. The page builds the list: the source layers first (they draw
only while the scene that needs them asks), then the animation layer, then
anything that draws on top. Because the sources draw earlier in the same frame,
the animation layer reads this frame's pictures.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        // The "live-pickup" scene's source layers: BELOW the catalogue's layer the picture layer (a
        // session drawn into a picture target) and the 3D scene of the graphics crate (both draw
        // only while that scene asks for them), so the strokes read THIS frame's pictures; ABOVE it
        // the small layer that shows the 3D picture itself.
        let (below, above) = crate::demo::live_pickup::source_layers();
        let mut all = below;
        // The "simulated-pond-2d" scene's wave field, stepped below the catalogue's layer (only
        // while that scene asks for it) so its refraction reads this frame's water.
        all.push(crate::demo::simulated_pond::source_layer());
        all.push(RendererHandle::new(layer));
        all.extend(above);
        (CanvasLayers::new(all), control)
```

**Watch for.** The animation layer never clears the canvas and draws over
whatever the layers below drew; a source that must not show on the canvas
draws into a picture target, not onto the canvas.

**See also.** The live-pickup and simulated-pond recipes in the Animation
blueprints; AGENT-README.txt, "LIVE COLOUR SOURCES AND PICTURE TARGETS".

### Add and remove a layer while the canvas runs

**When you want this.** A layer should come and go at run time - an overlay a
visitor switches off, a heads-up display.

**The shape.** Keep the layer's `RendererHandle` in `use_hook` alongside the
`CanvasLayers`. `remove(&h)` returns whether it was there; `push(h)` adds it
on top; the host prepares and sizes an added layer before its first frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    let toggle_overlay = {
        let layers = layers.clone();
        move |_| {
            if !layers.remove(&overlay) {
                layers.push(overlay.clone());
            }
            overlay_on.set(layers.contains(&overlay));
        }
    };
```

**Watch for.** Change the layers through the handle you passed to the canvas:
passing a new `CanvasLayers` to a mounted canvas changes nothing. Two handles
are equal when they wrap the same renderer, which is what `remove` and
`contains` compare.

### Write a layer that draws nothing and only watches input and frames

**When you want this.** A diagnostics read-out, an audio engine that needs a
per-frame call, or anything that must see the canvas's frames and input
without drawing.

**The shape.** A `CanvasRenderer` whose `render` records no pass and whose
`prepare` is the trait's default. It reads `frame.info` - including
`timestamp_ms`, the browser's `requestAnimationFrame` timestamp, and the
surface's size and scale - and publishes it through signals.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/input_readout.rs
impl CanvasRenderer for InputReadout {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let previous = self.stamp.peek().timestamp_ms;
        let interval_ms = if previous > 0.0 { frame.info.timestamp_ms - previous } else { 0.0 };
        let info = frame.info;
        self.stamp.set(FrameStamp { timestamp_ms: info.timestamp_ms, interval_ms, surface: (info.width, info.height), css: (info.css_width, info.css_height), surface_scale: info.surface_scale });
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/input_readout.rs
/// The modifier keys as the page writes them ("Shift+Ctrl", or "none").
pub fn modifier_names(modifiers: ModifierKeys) -> String {
    let names: Vec<&str> = [(modifiers.shift, "Shift"), (modifiers.ctrl, "Ctrl"), (modifiers.alt, "Alt"), (modifiers.meta, "Meta")].into_iter().filter(|(held, _)| *held).map(|(_, name)| name).collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join("+")
    }
}
```

**Watch for.**
- Draw from `frame.info.time`, never from `timestamp_ms`: the timestamp is the
  page's own time, never paused or scaled by the clock. Use it to hand a
  per-frame duty its timestamp so the page runs one animation-frame loop.
- `width`/`height` are the surface's pixels. `surface_scale` is below 1 only
  when the canvas would exceed the device's largest texture; use
  `frame.info.surface_ratio()` (not `pixel_ratio`) to map CSS pixels to the
  surface.

### Switch between several GPU scenes with buttons and a query parameter

**When you want this.** One page hosts several independent WebGPU scenes, and
only the one on show should draw. A query parameter opens a scene directly
(handy for links and browser tests).

**The shape.** One `scene` signal chooses both the filled button and the
component rendered below; each scene component owns its own canvas and clock,
so switching unmounts the old canvas and it stops drawing. A `key` forces a
fresh component when two scenes share one component type.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    // `?scene=on-the-page` opens the page scene directly.
    let mut scene = use_signal(|| {
        let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
        if search.trim_start_matches('?').split('&').any(|pair| pair == "scene=on-the-page") {
            SceneKind::OnThePage
        } else if search.trim_start_matches('?').split('&').any(|pair| pair == "scene=text") {
            SceneKind::Text
        } else if search.trim_start_matches('?').split('&').any(|pair| pair == "scene=letting-go") {
            SceneKind::LettingGo
        } else if let Some(kind) = DemoKind::from_query() {
            SceneKind::Demo(kind)
        } else {
            SceneKind::Viewer
        }
    });
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
        match scene() {
            SceneKind::Viewer => rsx! { ViewerScene { context: context.clone() } },
            SceneKind::Layers => rsx! { Scene { context: context.clone() } },
            SceneKind::Shaders => rsx! { ShaderScene { context: context.clone() } },
            SceneKind::Quad => rsx! { QuadScene { context: context.clone() } },
            SceneKind::Sprites => rsx! { SpriteScene { context: context.clone() } },
            SceneKind::Text => rsx! { TextScene { context: context.clone() } },
            SceneKind::LitShapes => rsx! { LitScene { context: context.clone() } },
            SceneKind::Skinned => rsx! { ModelScene { key: "{scene():?}", context: context.clone(), kind: ModelSceneKind::Skinned } },
            SceneKind::Morph => rsx! { ModelScene { key: "{scene():?}", context: context.clone(), kind: ModelSceneKind::Morph } },
            SceneKind::More => rsx! { MoreScene { context: context.clone() } },
            SceneKind::OnThePage => rsx! { PageScene { context: context.clone() } },
            SceneKind::LettingGo => rsx! { LettingGoScene { context: context.clone() } },
            SceneKind::Demo(kind) => rsx! { DemoScene { key: "{kind.slug()}", context: context.clone(), kind } },
        }
```

The buttons are styled from the same signal, so the filled button and the
scene drawn cannot disagree, and the current one carries `aria-current`:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    // THE CURRENT SCENE'S BUTTON is filled (a light fill with dark text and a white ring), every
    // other button stays dark: driven by the same `scene` signal that chooses what is drawn, so the
    // two cannot disagree; it also carries aria-current="true".
    let tab = |kind: SceneKind| {
        if scene() == kind {
            "rounded-md bg-sky-300 px-3 py-1.5 text-sm font-semibold text-slate-950 ring-2 ring-white"
        } else {
            "rounded-md bg-slate-800 px-3 py-1.5 text-sm text-slate-100 ring-1 ring-white/10 hover:bg-slate-700"
        }
    };
    let current = |kind: SceneKind| if scene() == kind { "true" } else { "false" };
```

**Watch for.** The `WebGpuCanvas` reads `context`, `layers`, `transparent` and
`clear_color` once, when the canvas element mounts. A scene that must start
again with new layers needs a new component (the `key` above), not new
properties on a live canvas.

### Leave a scene and get its graphics memory back

**When you want this.** A page shows a scene that holds a lot of memory on the
graphics card - shadow maps, textures, multisampled buffers - and the visitor
closes it, or goes on to another scene, while the page stays.

**The shape.** Everything made with the device lives INSIDE the component that
shows the canvas: the graphics context, the renderers, the model and the
canvas target belong to the layer, the layer belongs to the `CanvasLayers`,
and those belong to the component's `use_hook`. The page keeps only what it
fetched (the model's bytes). Leaving the scene is not rendering it: Dioxus
drops the component, that drops the layer, and the crates free what it held.

**Code.** The page renders the scene, or nothing in its place:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/letting_go_scene.rs
    rsx! {
        match (shown(), &*files) {
            (Shown::Scene, Some(Ok(files))) => rsx! { HeavyScene { context: context.clone(), files: files.clone(), frames, errors, class } },
            (Shown::Scene, Some(Err(error))) => rsx! { p { class: "text-red-300", "{error}" } },
            (Shown::Scene, None) => rsx! { p { "Fetching the model..." } },
            (Shown::Canvas, _) => rsx! { BareCanvas { context: context.clone(), frames, class } },
            (Shown::Nothing, _) => rsx! { p { id: "letting-go-nothing", class: "text-slate-300", "No scene is shown." } },
        }
```

The scene makes its layer, and with it the graphics context, in a hook of its
own:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/letting_go_scene.rs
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
```

and the layer owns what it draws with:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/letting_go_scene.rs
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
```

**Watch for.**
- A `GraphicsContext`, a `Model` or a clone of the layer's `RendererHandle`
  kept outside the component - in a static, a signal of the page, a running
  task - keeps its memory after the scene has gone. Keep the bytes instead.
- Set no timer and submit no empty work to make the browser give memory back:
  the crates do that.
- Asking a texture for its `view()` or `handle()` leaves its memory to the
  browser's garbage collector; hand the texture itself on.
- A visitor who leaves by a link that loads another page is another case: the
  browser keeps the whole page, with its device, for its Back button
  (`when_page_hides`).

**See also.** AGENT-README.txt, "THE MEMORY ON THE GRAPHICS CARD, AND LETTING
IT GO"; the sample's MAINTAINER-README.txt, THE MEMORY ON THE CARD, which says
how to measure it with this scene.

### Reuse one scene component for two variants with a kind enum

**When you want this.** Two scenes differ only in which model, clip, label and
read-out they use.

**The shape.** An enum names the variants and has small methods for every
difference (model name, async loader, first clip, probe, id prefix, label,
description). The scene component takes the kind as a property; element ids
are prefixed with `kind.id()` so both variants can be tested apart. The parent
gives each a `key` so a switch remounts the canvas.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_scene.rs
    /// Fetches the model: the archer's .glb file (and the colour map it names) for the glTF
    /// loader, the morph shape's blob (it is built in code on the backend and has no file).
    async fn load(self) -> Result<ModelSource, String> {
        let name = self.model();
        match self {
            ModelSceneKind::Skinned => {
                let request = ModelFileRequest { name: name.to_string(), file: "kenney-mini-forest/character-archer.glb".to_string(), pack: "kenney-mini-forest".to_string() };
                Ok(ModelSource::Files(model_files::fetch(&[request]).await?))
            }
            ModelSceneKind::Morph => {
                let bytes = page_cache::bytes(&format!("model:{name}"), async { models::model_data_bytes(name).await.map_err(|e| format!("The model '{name}' could not be read from the backend: {}", e.message())) }).await?;
                Ok(ModelSource::Blob(bytes))
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_scene.rs
#[component]
pub fn ModelScene(context: GpuContext, kind: ModelSceneKind) -> Element {
    // Fetched once for the life of the page (page_cache.rs): coming back asks for nothing.
    let loaded = use_resource(move || async move { kind.load().await });
```

### Show a second canvas of the same scene with some settings held

**When you want this.** A side-by-side comparison - anti-aliasing on and off,
two quality levels - where both canvases show the same moment from the same
camera.

**The shape.** Both canvases share the page's one `CanvasClock`. The first
canvas's layer publishes its camera into an `Rc<RefCell<Option<Camera>>>`
each frame; the second layer copies it, overrides the held settings, and
ignores input.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
        match &self.role {
            CanvasRole::First(shared) => {
                self.controller.update(time);
                self.controller.set_viewport(&self.camera, self.css.1);
                self.controller.apply(&mut self.camera);
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.demo.place_camera(time, &settings, &mut self.camera);
                }
                *shared.borrow_mut() = Some(self.camera);
            }
            CanvasRole::Second(shared, held) => {
                if let Some(camera) = shared.borrow().as_ref() {
                    self.camera = *camera;
                }
                for (key, value) in held.iter() {
                    settings.set(key, *value);
                }
            }
        }
```

`self.css` is the canvas size in CSS pixels: just before this block the layer
sets it to the frame's width and height divided by
`frame.info.surface_ratio()`. `set_viewport` takes the canvas height in CSS
pixels, so the first canvas passes `self.css.1`.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
    fn input(&mut self, input: &CanvasInput) {
        if matches!(self.role, CanvasRole::Second(..)) {
            return;
        }
        let used = match self.gpu.as_mut() {
            Some(gpu) => gpu.demo.input(input, &self.camera, self.css),
            None => false,
        };
        if !used {
            self.controller.input(input);
        }
    }
```

The held settings of the anti-aliasing comparison:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/antialiasing.rs
/// What the second canvas holds: anti-aliasing Off.
pub const COMPARISON: &[(&str, f32)] = &[("aa", 1.0)];
```

**Watch for.** The `input` block above also shows the shell's rule for demos
that use the pointer themselves: when the demo's `input` returns true (a
pick, a stir of the water), the orbit controller does not get the event.

**See also.** "Switch anti-aliasing (4x MSAA) on and off while the page runs"
in BLUEPRINTS-LightingAndEffects.md; "Host many feature scenes on one shell
through a small Demo trait" in BLUEPRINTS-ScenesAndModels.md.

## The clock

### Seek the clock and change its speed from buttons

**When you want this.** Scrub an animated scene back and forward, or play it
at half speed - every layer, auto-orbit and animation player following.

**The shape.** Button handlers call `clock.seek(seconds)` and
`clock.set_speed(s)` on the page's `CanvasClock`; the layers read
`frame.info.time` and so follow.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
    // The clock's own seek and speed: every layer (the actors, the auto-orbit) follows them.
    let seek_back = {
        let clock = clock.clone();
        move |_| clock.seek((clock.elapsed() - 5.0).max(0.0))
    };
    let seek_forward = {
        let clock = clock.clone();
        move |_| clock.seek(clock.elapsed() + 5.0)
    };
    let mut speed = use_signal(|| 1.0f64);
    let toggle_speed = {
        let clock = clock.clone();
        move |_| {
            let next = if speed() == 1.0 { 0.5 } else { 1.0 };
            clock.set_speed(next);
            speed.set(next);
        }
    };
```

**Watch for.** The frame after a seek has delta 0; anything that adds up
deltas into its own time never sees the jump. Read `frame.info.time`, or
detect the jump as "Play model animation clips on the clock and land on the
right pose after a seek" in BLUEPRINTS-ScenesAndModels.md does.

### React to a named point on the clock in every layer in the same frame

**When you want this.** Several layers must change at one moment of a
timeline - a title comes in, the scene brightens - without knowing of each
other, and the moment must survive pauses and seeks.

**The shape.** The page defines the point once on the clock
(`define_point(name, seconds)`). Each layer asks its frame:
`point_reached(name)` is true from that time on; `point_crossed(name)` is true
in the one frame that steps over it.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
/// The clock's named point at which the overlay appears and the triangle turns lighter.
pub const TITLE_IN: &str = "title in";
/// Where on the clock's timeline "title in" is, in seconds.
const TITLE_IN_SECONDS: f64 = 2.0;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/overlay.rs
        if !frame.point_reached(TITLE_IN) {
            return;
        }
        if self.shown_at.peek().is_none() {
            self.shown_at.set(Some(frame.info.number));
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
        if self.spinning {
            self.angle += SPIN_SPEED * frame.info.delta as f32;
        }
        let lit = frame.point_reached(TITLE_IN);
        if lit && self.lit_at.peek().is_none() {
            self.lit_at.set(Some(frame.info.number));
        }
```

The page shows both frame numbers side by side; they are always equal:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
        p { class: "text-slate-300",
            "\"{TITLE_IN}\" at {TITLE_IN_SECONDS} s: triangle lit in frame "
            span { id: "triangle-point-frame", class: "font-mono text-white", "{frame_of(lit_at())}" }
            ", overlay shown in frame "
            span { id: "overlay-point-frame", class: "font-mono text-white", "{frame_of(shown_at())}" }
        }
```

**Watch for.**
- A name that is not defined gives `false`/`None` silently; check
  `frame.points.contains(name)` where a misspelt name must not pass.
- The triangle adds up `delta` for its spin; that is right for something meant
  to ignore seeks. Anything that must land on the same pose after a seek reads
  `frame.info.time` instead (the first frame, the frame after a seek and the
  frame after a resume have delta 0).

## Reporting to the page, and GPU errors

### Report per-frame state from a layer to the page through signals

**When you want this.** The page shows live numbers from the drawing (a frame
count, the current rotation) without the layer knowing anything about the
page's markup.

**The shape.** The page creates `Signal`s and hands them to the layer's
constructor. The layer `set`s them in `render`/`input`, comparing with `peek()`
first so a signal changes only when the value does. Each read-out is its own
small component, so only it renders again every frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
    fn publish_view(&mut self) {
        let degrees = self.angle.to_degrees().rem_euclid(360.0);
        let view = View { degrees, scale: self.scale, spinning: self.spinning };
        if *self.view.peek() != view {
            self.view.set(view);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
/// The frame counter (its own component, so that only it renders again every frame).
#[component]
fn FrameCounter(frames: Signal<u64>) -> Element {
    rsx! {
        p { class: "text-slate-300", "Frames drawn: " span { id: "frame-count", class: "font-mono text-white", "{frames}" } }
    }
}
```

A component that shows something the clock knows (not a signal) reads the
frame counter's signal only to be rendered again with it:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
#[component]
fn ClockReadout(frames: Signal<u64>, clock: CanvasClock, lit_at: Signal<Option<u64>>, shown_at: Signal<Option<u64>>) -> Element {
    let _ = frames();
    let state = if clock.is_paused() { "paused" } else { "running" };
    let frame_of = |at: Option<u64>| at.map(|n| n.to_string()).unwrap_or_else(|| "not yet".to_string());
    rsx! {
        p { class: "text-slate-300",
            "Clock " span { id: "clock-time", class: "font-mono text-white", "{clock.elapsed():.3}" } " s, "
            span { id: "clock-state", "{state}" }
        }
```

### Collect GPU errors every frame and show them on the page

**Also seen in.** `frontends/graphics/src/sprites.rs`, `model_layer.rs`, the feature demos under `demos/`

**When you want this.** WebGPU reports most validation errors later and
asynchronously; you want them visible rather than lost in the console.

**The shape.** The layer drains `graphics.take_errors()` at the end of each
`render` (a subscription to the device's one error handler) and pushes what
comes out, together with its own `Result` failures, into a capped signal the
page lists.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad.rs
    fn report(&mut self, error: String) {
        let mut errors = self.errors.write();
        if errors.len() < 20 {
            errors.push(error);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad.rs
        if let Some(error) = failure {
            self.report(error);
        }
        for error in graphics.take_errors() {
            self.report(error.to_string());
        }
```

**Watch for.** Never call `device.on_uncaptured_error` or
`set_device_lost_callback` yourself: WebGPU allows one of each per device, and
codebrix-webgpu installs them so every library on the device can subscribe.

**See also.** "Wrap an AnimationLayer to count GPU errors and frames into
signals", the same idea with the WebGpu crate's own subscription;
AGENT-README.txt, "WebGPU'S ERRORS: ONE HANDLER PER DEVICE, ANY NUMBER OF
READERS".

### Wrap an AnimationLayer to count GPU errors and frames into signals

**Also seen in.** `frontends/animation/src/demo/page.rs`, `DemoLayer` (the same wrapper with keys, pointer input and read-outs)

**When you want this.** The page shows a frame counter and an "errors while
drawing" count beside the canvas - for a person watching, and for a browser
test that waits for frames and expects zero errors.

**The shape.** A small struct implements `CanvasRenderer` around the
`AnimationLayer`: it forwards `prepare`, `resize` and `render`, subscribes to
the context's errors on the first `prepare`, and after every `render` takes the
errors that arrived and writes the counts into Dioxus signals the page shows.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
/// The page's layer: the session rebuilt for the frame's time, drawn WITHOUT its background (the
/// layer default), and the device's error count.
struct PageLayer {
    inner: AnimationLayer,
    errors: Option<GpuErrorSubscription>,
    error_count: Signal<usize>,
    frames: Signal<u64>,
}

impl CanvasRenderer for PageLayer {
    fn prepare(&mut self, context: &GpuContext, target: &CanvasTarget) {
        if self.errors.is_none() {
            self.errors = Some(context.subscribe_errors());
        }
        self.inner.prepare(context, target);
    }

    fn resize(&mut self, context: &GpuContext, width: u32, height: u32) {
        self.inner.resize(context, width, height);
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        self.inner.render(frame);
        let new = self.errors.as_ref().map(|e| e.take().len()).unwrap_or(0);
        if new > 0 {
            let count = *self.error_count.peek();
            self.error_count.set(count + new);
        }
        self.frames.set(frame.info.number);
    }
}
```

The main demo page's `DemoLayer` keeps the messages as well as the count, so
the page can list each one:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let new_errors: Vec<String> = self.errors.as_ref().map(|e| e.take().iter().map(|x| x.to_string()).collect()).unwrap_or_default();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
            p { class: "mt-1 text-slate-300", "Errors while drawing: " span { id: "demo-error-count", class: "font-mono text-white", "{v.errors.len()}" } }
            for error in v.errors.iter() {
                p { class: "font-mono text-red-300", "{error}" }
            }
```

**Watch for.**
- The count is read with `peek()` rather than a subscribing read: `render`
  runs on the host's frame loop, not inside a component, so it should write
  the signal without subscribing to it.
- Never install `on_uncaptured_error` or a device-lost callback yourself: the
  crate installs the one handler per device and every subscription sees every
  error. Installing your own takes the errors away from all of them.
- An unread subscription keeps only the newest errors and counts the rest;
  take them every frame.
- The errors are the device's, not one library's: two libraries on one device
  each see every error.

**See also.** "Collect GPU errors every frame and show them on the page", the
graphics crate's `take_errors()`; AGENT-README.txt, "WebGPU'S ERRORS: ONE
HANDLER PER DEVICE, ANY NUMBER OF READERS".

### Show that two libraries on one device both see its errors

**When you want this.** Two libraries (say, the graphics crate and the
animation crate, or two graphics contexts) share the page's device, and you
want to be sure neither steals the other's WebGPU errors.

**The shape.** Two `GraphicsContext`s wrap the same `GpuContext`. A buffer
WebGPU must refuse is created; empty submissions make the device do work so
the browser delivers the error; both contexts' `take_errors()` must return
it once each, and a context made afterwards must see none.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprite_scene.rs
/// Two contexts on one device, one deliberate error: both must see it, once each; a third
/// context made afterwards must not.
async fn check_shared_errors(context: &GpuContext) -> String {
    let first = GraphicsContext::wrap_gpu_context(context);
    let second = GraphicsContext::wrap_gpu_context(context);
    let refused = first.create_buffer(16, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::UNIFORM, Some(REFUSED_LABEL));
    if refused.is_err() {
        return "FAILED: the library refused the buffer itself".to_string();
    }
    let mut first_errors = Vec::new();
    let mut second_errors = Vec::new();
    for _ in 0..40 {
        // The browser hands the error over when the device does work: an empty submission makes
        // it do some (a page that draws does that every frame anyway).
        first.queue().submit(std::iter::empty());
        browser::sleep_ms(50).await;
        first_errors.extend(first.take_errors());
        second_errors.extend(second.take_errors());
        if !first_errors.is_empty() && !second_errors.is_empty() {
            break;
        }
    }
```

The canvas's own layer, made before the error, receives it too; it tells it
apart from drawing errors by the buffer's label:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
    fn report(&mut self, error: String) {
        if error.contains(REFUSED_LABEL) {
            // Not a drawing error: the check's deliberate one, which reaches this context too.
            *self.deliberate.write() += 1;
            return;
        }
```

**Watch for.**
- WebGPU does not say which library caused an error: every subscription on the
  device sees every error that arrives while it exists.
- `codebrix_webplatform::browser::sleep_ms` is the platform crate's async
  sleep for the browser.
- A button that starts the async check guards against a second start with a
  `checking` signal and is `disabled` while it runs.

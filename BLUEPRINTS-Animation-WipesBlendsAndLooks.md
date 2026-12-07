# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: on the page, render-time looks, blends and wipes

These recipes are about how a finished drawing session is put on the screen.
They start with the rule that makes everything else work - a session rebuilt
from the frame's time that never reads a clock - and float an animation over
an ordinary web page through a frameless transparent canvas, then rebuild a
scene's session from its page controls when those controls change what is
built.

Two recipes keep lines as the design wants them: a stroke width fixed while
its shape scales, and a path roughened into a hand-drawn line that boils as a
pure function of the time. The rest choose a look when the session is
rendered, without changing the session: one rich test drawing shown as
authored, as a line drawing or flat; one session multiplied, screened or
faded over another; and a wipe between two renders with a soft straight edge
or an iris. Reach for this file when the same artwork should appear in more
than one way, or when an animation has to sit on a page rather than in a box.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Rebuild a session from the frame's time and never read a clock](#rebuild-a-session-from-the-frames-time-and-never-read-a-clock)
- [Float an animation on the web page through a frameless transparent canvas](#float-an-animation-on-the-web-page-through-a-frameless-transparent-canvas)
- [Rebuild a scene's session when its controls change](#rebuild-a-scenes-session-when-its-controls-change)
- [Keep a stroke's width fixed while its shape scales](#keep-a-strokes-width-fixed-while-its-shape-scales)
- [Roughen a path into a hand-drawn line, and let it boil](#roughen-a-path-into-a-hand-drawn-line-and-let-it-boil)
- [Build a rich test drawing with gradients, effects, a mask and a frame vignette](#build-a-rich-test-drawing-with-gradients-effects-a-mask-and-a-frame-vignette)
- [Draw one session three ways: as authored, as a line drawing, flat](#draw-one-session-three-ways-as-authored-as-a-line-drawing-flat)
- [Draw one session over another with a blend mode and an opacity](#draw-one-session-over-another-with-a-blend-mode-and-an-opacity)
- [Wipe between two renders with a soft straight edge or an iris](#wipe-between-two-renders-with-a-soft-straight-edge-or-an-iris)

## Related blueprints

- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - sessions, layers, the scene framework and drawing a second session into part of the frame
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - the effects and layer transitions the looks keep or drop
- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - stroke sets drawn with these looks
- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - the canvas, its transparency and making a WebGPU animation optional
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the page controls a scene declares and reads
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## A session on the page

### Rebuild a session from the frame's time and never read a clock

**Also seen in.** every scene's `render(seconds, ...)` under `samples/GraphicsDemo/frontends/animation/src/demo/`

**When you want this.** The simplest way to animate with the crate: a function
that says what the drawing looks like at a time, called each frame with the
frame's time. Pausing, seeking and replaying the host's clock then just work,
because nothing drawn reads a clock of its own.

**The shape.** `build(session, seconds)` adds a layer (getting the same layer
back each frame by name), clears it, adds the shapes for that time, and sets
the session's time. The `AnimationLayer` callback calls it with
`frame.info.time` and then renders the session into the frame's scene.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
/// What the session shows at a time (seconds): it never reads a clock.
fn build(session: &mut DrawingSession, seconds: f64) {
    let fonts = session.fonts().clone();
    let t = seconds as f32;
    let layer = session.add_layer("Floating", Color::WHITE);
    layer.clear();
    // Three translucent discs drifting across the page.
    for (k, color) in [Color::from_rgba(255, 90, 120, 150), Color::from_rgba(90, 200, 255, 150), Color::from_rgba(255, 200, 60, 150)].into_iter().enumerate() {
        let phase = t * 0.6 + k as f32 * 2.1;
        let x = 640.0 + 420.0 * phase.sin();
        let y = 330.0 + 140.0 * (phase * 1.3).cos();
        layer.add_shape(CircleShape::new(x, y, 90.0, ShapeOptions { color: Some(color), is_filled: true, ..ShapeOptions::default() }).unwrap());
    }
    // A card with an opaque outline and a translucent body, gliding left and right, with text.
    let card_x = 120.0 + 260.0 * (1.0 + (t * 0.5).sin());
    layer.add_shape(RectangleShape::new(card_x, 520.0, 380.0, 120.0, RectangleShapeOptions { color: Some(Color::from_rgba(20, 24, 40, 110)), is_filled: true, corner_radius: 18.0, ..RectangleShapeOptions::default() }).unwrap());
    layer.add_shape(RectangleShape::new(card_x, 520.0, 380.0, 120.0, RectangleShapeOptions { stroke_thickness: 3.0, color: Some(Color::from_rgb(255, 255, 255)), corner_radius: 18.0, ..RectangleShapeOptions::default() }).unwrap());
    layer.add_shape(TextShape::new("Floating on the page", card_x + 190.0, 592.0, 34.0, &fonts, TextShapeOptions { color: Some(Color::WHITE), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap());
```

**Watch for.** Shapes are added in calibrated units: the session was made with
`calibration_size: (1280, 720)` and the renderer maps those units onto the
canvas's real pixel size, so `build` never needs the device pixel ratio.

**See also.** "Write a scene as a DemoScene that records into a VectorScene at
a given time" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; AGENT-README.txt "THE RULE:
NOTHING DRAWN READS A CLOCK".

### Float an animation on the web page through a frameless transparent canvas

**Also seen in.** AGENT-README.txt "DRAWING ON THE PAGE"

**When you want this.** The animation is decoration on an ordinary HTML page -
shapes and text that drift over the page's own gradient, pattern and copy -
rather than a picture in a box. Nothing of the canvas should show except what
the drawing session draws, and translucent shapes should blend with the page
with no fringes.

**The shape.** The page lays out its own background and text with Tailwind
classes. A `WebGpuCanvas` with `transparent: true` lies absolutely positioned
over them, with no border, ring, rounded corners or background in its classes.
Its one layer is an `AnimationLayer` whose callback rebuilds a
`DrawingSession` for the frame's time and calls `render` - which, for a session
drawn as a layer, leaves the session's background out by default. The session
has a background colour all the same; it is simply not drawn.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
/// The frameless transparent canvas, on the boundary's context (`use_gpu`).
#[component]
fn PageCanvas(clock: CanvasClock, hidden: Signal<bool>, error_count: Signal<usize>, frames: Signal<u64>, fonts: FontRegistry) -> Element {
    let context = use_gpu();
    let layers = use_hook(|| {
        let session = Rc::new(RefCell::new(DrawingSession::new(DrawingSessionOptions { calibration_size: (WIDTH as u32, HEIGHT as u32), layer_opacity: 255, background_fill_color: Color::from_rgb(18, 20, 30), fonts: Some(fonts.clone()), ..DrawingSessionOptions::default() })));
        // The session HAS a background colour - and, drawn as a layer, leaves it out by default.
        let inner = AnimationLayer::new(move |frame, scene| {
            let mut s = session.borrow_mut();
            build(&mut s, frame.info.time);
            s.render(scene, frame.info.width, frame.info.height);
        });
        CanvasLayers::single(RendererHandle::new(PageLayer { inner, errors: None, error_count, frames }))
    });
    let canvas_class = if hidden() { "invisible absolute inset-0 block h-[720px] w-[1280px] touch-none select-none" } else { "absolute inset-0 block h-[720px] w-[1280px] touch-none select-none" };
    rsx! {
        WebGpuCanvas {
            context,
            layers,
            clock,
            transparent: true,
            id: "page-canvas",
            label: "Shapes and text drawn by the animation crate, floating over the page.",
            class: canvas_class,
        }
    }
}
```

The page underneath is plain markup; the canvas sits inside the same
`relative` container, over it:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
        div { id: "page-surface", class: "relative h-[720px] w-[1280px] overflow-hidden bg-linear-to-br from-emerald-200 via-sky-200 to-violet-300",
            div { class: "absolute inset-0 grid grid-cols-8 grid-rows-4",
                for i in 0..32 {
                    div { key: "{i}", class: if (i / 8 + i) % 2 == 0 { "bg-white/30" } else { "" } }
                }
            }
            div { class: "absolute inset-x-12 top-10 text-slate-800",
                h2 { class: "text-4xl font-bold", "An animation on the page" }
                p { class: "mt-3 max-w-2xl text-lg", "This gradient, the checker pattern and this text belong to the page (HTML and CSS). The canvas over them has no frame and a transparent background; the drawing session leaves its background out, so only its shapes and text appear. The animation is optional: a browser without WebGPU leaves it out and shows this page alone, with no message." }
            }
```

**Watch for.**
- A session drawn as a layer leaves its background out by default. When a
  scene does want the background, ask for it: `render_with_background`, or
  `render_with` with `SessionRenderOptions { include_background: true, .. }`.
- Any frame on the canvas or its container - a ring, a border, rounded
  corners, a background class - shows as part of the drawing. Keep the canvas's
  classes to position and size.
- To see the page without the drawing at the same place (or read it back in a
  test), the sample swaps in Tailwind's `invisible` class rather than an inline
  style or removing the canvas, so layout does not move.
- On a transparent canvas the host draws the layers into a texture of its
  own and, after the last layer, writes it onto the surface sRGB-encoded and
  premultiplied - the form the browser composites. Translucent shapes blend
  with the page exactly and anti-aliased edges show no fringe; there is
  nothing to correct in the scene. That pass costs one full-canvas draw per
  frame, on transparent canvases only.

**See also.** "Make a WebGPU animation optional with WebGpuBoundary and no
fallback" in BLUEPRINTS-GpuSetupAndSurfaces.md; "Rebuild a session from the
frame's time and never read a clock"; AGENT-README.txt "DRAWING ON THE PAGE".

### Rebuild a scene's session when its controls change

**Also seen in.** session_blend.rs and paint_override.rs (rebuild only the frame session, only when "show" changes); wipe.rs (only keeps the settings: everything is read at render time)

**When you want this.** A scene has page controls (sliders, toggles, choices)
that change what is built - which tracks are bound, whether a camera exists -
not just how it is rendered. The simplest correct answer is to build the
session again from the settings.

**The shape.** The scene lists its `CONTROLS` and `LEGEND` as constants and
returns them from `controls()` and `legend()`. One `build(fonts, settings)`
function makes the whole session; the constructor calls it with
`Settings::from_controls(CONTROLS)` (every control at its default) and
`apply_settings` calls it again with the new values. Values that only affect a
read-out are computed in `render` and returned from `readouts()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
const CONTROLS: &[Control] = &[
    Control::Slider { key: "scale", label: "Largest scale", min: 1.0, max: 4.0, step: 0.25, default: 3.0 },
    Control::Toggle { key: "swing", label: "Scale swings with the clock", default: true },
    Control::Slider { key: "still-scale", label: "Scale when not swinging", min: 0.25, max: 4.0, step: 0.25, default: 2.0 },
    Control::Slider { key: "zoom", label: "Camera zoom (the view)", min: 0.5, max: 2.0, step: 0.1, default: 1.0 },
];
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
impl FixedWidthScene {
    pub fn new(fonts: &FontRegistry) -> FixedWidthScene {
        let settings = Settings::from_controls(CONTROLS);
        FixedWidthScene { session: build(fonts, &settings), fonts: fonts.clone(), settings, scale_now: 0.5 }
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.scale_now = scale_at(&self.settings, seconds);
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }

    fn controls(&self) -> &'static [Control] {
        CONTROLS
    }

    fn apply_settings(&mut self, settings: &Settings) {
        self.settings = settings.clone();
        self.session = build(&self.fonts, settings);
    }

    fn legend(&self) -> &'static [&'static str] {
        LEGEND
    }

    fn readouts(&self) -> Vec<Readout> {
        vec![
            Readout::new("scale-now", "Element scale now", format!("{:.3}", self.scale_now)),
            Readout::new("expected", "Square's top edge, frame units (scaling / fixed)", format!("{:.2} / {:.2}", WIDTH * self.scale_now, WIDTH)),
            Readout::new("square", "Measured square: centre x, rows' centre y (frame units)", format!("{SQUARE_X} / {} {}", ROWS[0], ROWS[1])),
        ]
    }
```

The read-out value comes from evaluating the same track the session binds, at
the same time - a track is a plain value with `evaluate(t)`:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
/// The scale the tracks give at a time (for the read-out).
fn scale_at(settings: &Settings, seconds: f64) -> f32 {
    if !settings.on("swing") {
        return settings.get("still-scale");
    }
    swing(settings.get("scale")).evaluate(seconds).unwrap_or(1.0)
}
```

**Watch for.** Rebuilding is cheap for a scene of a few dozen shapes but
throws away anything cached on the session; a scene whose controls only change
render options (look, blend, opacity, wipe progress) should keep its sessions
and read the settings in `render`, as the session-blend, paint-override and
wipe scenes do.

**See also.** "Rebuild a drawn shape only when the settings that shape it
change" in BLUEPRINTS-Animation-PaintingWithStrokeSets.md for a scene that
keeps its session; "Give a scene its own controls,
legend and read-outs on the page" in BLUEPRINTS-ApplicationAndBuild.md.

## Lines that keep their weight or look hand-drawn

### Keep a stroke's width fixed while its shape scales

**Also seen in.** paint_override.rs (a fixed-width line look); AGENT-README.txt "FIXED-WIDTH STROKES"

**When you want this.** Diagram lines, outlines and dashes should keep one
weight while the shapes they outline grow, shrink or are squashed by an uneven
scale - the line of a map symbol, the outline of a node that pulses. By
default a stroke scales with its element.

**The shape.** A `PathStrokeStyle` whose options carry
`width_mode: StrokeWidthMode::Fixed` keeps its width (and its dash lengths) in
the drawing's own units, whatever the element's transform, its groups' or its
layer's. It applies to `PathShape` strokes and `TextBlockShape` outlines, and
in SVG to strokes marked `vector-effect="non-scaling-stroke"`. The view still
scales everything alike: the calibration and the session camera's zoom.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
fn style(mode: StrokeWidthMode, dashes: bool) -> PathStrokeStyle {
    PathStrokeStyle::new(WIDTH, PathStrokeStyleOptions { width_mode: mode, dash_pattern: dashes.then(|| vec![10.0, 6.0]), ..Default::default() }).unwrap()
}

/// The swing of the scale track: 0.5 -> `most` -> 0.5 every 4 s, looping.
fn swing(most: f32) -> FloatTrack {
    FloatTrack::from_keys(&[(0.0, 0.5, EasingKind::Linear), (2.0, most, EasingKind::SineInOut), (4.0, 0.5, EasingKind::SineInOut)]).unwrap().with_loop_mode(TrackLoopMode::Loop)
}
```

Each row draws the same four shapes, once with the default mode and once with
`Fixed`; each element gets a scale transform about its own centre so a bound
`Scale` track grows it in place, and the circle is squashed by binding
`ScaleX` and `ScaleY` separately:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
    let layout = session.layout_text("Fixed", 40.0, None, None).unwrap();
    let mut elements = Vec::new();
    for (row, mode) in [(0usize, StrokeWidthMode::ScalesWithElement), (1, StrokeWidthMode::Fixed)] {
        let y = ROWS[row];
        let color = if row == 0 { ink } else { ACCENT };
        let star = PathGeometry::star(PointF::new(190.0, y), 30.0, 13.0, 5, 0.0).unwrap();
        let star = session.draw_shape(DrawingShape::from(PathShape::with_style(star, style(mode, false), Some(color), None, None)).with_transform(DrawingTransform::scale(1.0, PointF::new(190.0, y))));
        let circle = PathGeometry::circle(PointF::new(420.0, y), 28.0);
        let circle = session.draw_shape(DrawingShape::from(PathShape::with_style(circle, style(mode, true), Some(color), None, None)).with_transform(DrawingTransform::scale(1.0, PointF::new(420.0, y))));
        let text = TextBlockShape::with_stroke(layout.clone(), 640.0 - layout.width() / 2.0, y - layout.height() / 2.0, style(mode, false).with_width(1.5).ok(), TextBlockStrokeOptions { stroke_color: Some(color), ..Default::default() }).unwrap();
        let text = session.draw_shape(DrawingShape::from(text).with_transform(DrawingTransform::scale(1.0, PointF::new(640.0, y))));
        let square = PathGeometry::rectangle(RectangleF::new(SQUARE_X - SQUARE_HALF, y - SQUARE_HALF, 2.0 * SQUARE_HALF, 2.0 * SQUARE_HALF));
        let square = session.draw_shape(DrawingShape::from(PathShape::with_style(square, style(mode, false), Some(color), None, None)).with_transform(DrawingTransform::scale(1.0, PointF::new(SQUARE_X, y))));
        elements.push((star, circle, text, square));
    }
    let track = || if settings.on("swing") { swing(settings.get("scale")) } else { constant(settings.get("still-scale")) };
    for (star, circle, text, square) in elements {
        let mut animations = session.animations_mut();
        animations.bind(star, AnimatedProperty::Scale, track()).unwrap();
        animations.bind(text, AnimatedProperty::Scale, track()).unwrap();
        animations.bind(square, AnimatedProperty::Scale, track()).unwrap();
        // The circle is squashed: its width follows the swing, its height stays 1.
        animations.bind(circle, AnimatedProperty::ScaleX, track()).unwrap();
        animations.bind(circle, AnimatedProperty::ScaleY, constant(1.0)).unwrap();
    }
```

The SVG equivalent is an attribute on the line, and a camera zoom scales both
rows alike because it is the view:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<rect x="0.5" y="0.5" width="9" height="9" fill="#1c2236" stroke="#5a6488" stroke-width="0.1"/>
<line x1="1" y1="3" x2="9" y2="3" stroke="#ffb048" stroke-width="0.6"/>
<line x1="1" y1="7" x2="9" y2="7" stroke="#8fd3ff" stroke-width="0.6" vector-effect="non-scaling-stroke"/>
</svg>"##;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fixed_width.rs
    session.add_layer("Svg", ink);
    let svg = Arc::new(DrawingSvg::from_svg(SVG, &DrawingSvgOptions::default()).unwrap());
    session.draw_svg(&svg, RectangleF::new(990.0, 180.0, 240.0, 240.0), DrawingSvgAspect::Meet);
    let zoom = settings.get("zoom");
    if (zoom - 1.0).abs() > 1e-3 {
        let mut camera = DrawingCamera::new();
        camera.set_zoom(zoom).unwrap();
        session.set_camera(Some(camera));
    }
```

**Watch for.**
- The basic shapes' `stroke_thickness` (rectangle, circle, line, polyline ...)
  has no stroke style and always scales: use a `PathShape` (`PathGeometry::
  rectangle`, `circle`, `star`) for a fixed-width outline. Lottie strokes do not
  take it either.
- Cost: a fixed-width stroke is expanded in the drawing's space, so one whose
  own transform changes is stroked again every frame; a scaling stroke reuses
  its outline while it moves.
- For a width in CSS pixels of the page (a hairline that stays one CSS pixel
  on a 2x screen) there is a third mode, `StrokeWidthMode::CssPixels`, with
  `SessionRenderOptions::pixel_ratio` passed each frame.
- A one-key `FloatTrack` (`constant` here) is how to bind a fixed value.

### Roughen a path into a hand-drawn line, and let it boil

**Also seen in.** AGENT-README.txt "SKETCHED LINES"

**When you want this.** Line art should look drawn by hand - slightly wobbly,
gone over twice - and optionally "boil" like a drawn film, with the line
redrawn several times a second, while staying a pure function of the time so
pausing freezes it and a seek shows the same line.

**The shape.** `geometry.sketch(&SketchOptions { roughness, wobble_length,
passes, seed, corner_angle_degrees })` returns an ordinary roughened
`PathGeometry`, stroked like any other path. `options.boiled(seconds, rate)`
moves the seed on `rate` times a second of the time passed in. Because each new
seed is new geometry, the scene rebuilds its layers only when the settings or
the boil step (`strokes::boil_epoch(seconds, rate)`) change.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/sketch.rs
/// The settings of a grid cell (column, row) for the scene's controls.
pub fn cell_options(settings: &Settings, column: usize, row: usize) -> SketchOptions {
    let (wobble, passes) = if settings.get("mode") as usize == 1 { (settings.get("wobble"), PASSES[row]) } else { (WOBBLE[row], settings.get("passes") as u32) };
    SketchOptions { roughness: ROUGHNESS[column], wobble_length: wobble, passes, seed: settings.get("seed") as u64, corner_angle_degrees: settings.get("corner") }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/sketch.rs
    fn rebuild(&mut self, seconds: f64) {
        let rate = self.settings.get("boil");
        let epoch = boil_epoch(seconds, rate);
        if self.built.as_ref().is_some_and(|(s, e)| *s == self.settings && *e == epoch) {
            return;
        }
        let settings = self.settings.clone();
        let fonts = self.fonts.clone();
        let paper = self.session.get_layer_mut("Paper").unwrap();
        paper.clear();
        paper.add_shape(fill_rect(16.0, 96.0, 1248.0, 616.0, Some(PAPER), 6.0));
        let pen = PathStrokeStyle::new(2.0, PathStrokeStyleOptions::default()).unwrap();
        let cells = self.session.get_layer_mut("Cells").unwrap();
        cells.clear();
        let mode = settings.get("mode") as usize;
        for row in 0..4 {
            for column in 0..4 {
                let (x, y) = (GRID_X + column as f32 * CELL_W, GRID_Y + row as f32 * CELL_H);
                let drawing = house(x + 64.0, y + 16.0, 0.8);
                if settings.on("under") {
                    cells.add_shape(PathShape::with_style(drawing.clone(), pen.clone(), Some(Color::from_rgba(120, 150, 220, 90)), None, None));
                }
                let options = cell_options(&settings, column, row).boiled(seconds, rate);
                cells.add_shape(PathShape::with_style(drawing.sketch(&options).unwrap(), pen.clone(), Some(INK), None, None));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/sketch.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.rebuild(seconds);
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

The drawing itself is SVG path data parsed with `PathGeometry::parse` - one
path of several contours with straight walls, a roof apex, a round window, an
arched door and a wavy ground line, so corners and curves can both be seen:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/sketch.rs
    let text = format!(
        "M {} L {} L {} L {} Z M {} L {} L {} Z {} M {} L {} C {} {} {} L {} M {} C {} {} {} S {} {}",
        p(0.0, 45.0), p(120.0, 45.0), p(120.0, 125.0), p(0.0, 125.0),
        p(-12.0, 45.0), p(60.0, -5.0), p(132.0, 45.0),
        window,
        p(78.0, 125.0), p(78.0, 92.0), p(78.0, 76.0), p(102.0, 76.0), p(102.0, 92.0), p(102.0, 125.0),
        p(-20.0, 132.0), p(10.0, 124.0), p(40.0, 140.0), p(70.0, 132.0), p(130.0, 124.0), p(150.0, 132.0)
    );
    PathGeometry::parse(&text).unwrap()
```

**Watch for.**
- The defaults are roughness 2, wobble length 30, passes 2, seed 1, corner
  angle 30; lengths are in the path's own units. Low roughness with a long
  wobble reads as calm; high roughness with a short wobble as a scribble.
- Turns sharper than the corner angle stay sharp points; gentler turns are
  smoothed through.
- 8 to 12 boil steps a second looks like a drawn film. Pass the FRAME's time to
  `boiled`, never a clock of your own.
- It roughens the path, not the pen: the stroke has one width and one colour.
- Sketch once per seed step, not once per frame - the guard on `built` above
  does exactly that.

## Looks, blends and wipes chosen when a session is rendered

### Build a rich test drawing with gradients, effects, a mask and a frame vignette

**Also seen in.** wipe.rs (draws a day and a night version of it)

**When you want this.** A single drawing that exercises most element kinds -
gradient fills, a glowing disc, a blurred drifting ellipse, an SVG, a picture,
a dashed path, a group masked inside a star, text, a drop-shadowed badge, a
layer vignette - so that looks, wipes and effects can be judged on something
realistic. It is also a compact reference for how each is added.

**The shape.** `rich_session(fonts, night)` makes a 640 x 360 session layer by
layer. Effects are attached to an element with `DrawingShape::with_effects`
(`DrawingEffects::glow`, `blur`, `drop_shadow`); a group gets a mask with
`set_mask(Some(DrawingMask::inside(path)))`; a layer gets frame operations with
`set_frame_operations`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paint_override.rs
pub fn rich_session(fonts: &FontRegistry, night: bool) -> DrawingSession {
    let mut session = create_session(640, 360, if night { Color::from_rgb(8, 10, 30) } else { Color::from_rgb(170, 200, 240) }, fonts);
    let (top, bottom) = if night { (Color::from_rgb(10, 14, 48), Color::from_rgb(60, 40, 110)) } else { (Color::from_rgb(70, 130, 220), Color::from_rgb(250, 210, 160)) };
    let sky = session.add_layer("Sky", Color::WHITE);
    sky.add_shape(RectangleShape::with_fill(0.0, 0.0, 640.0, 230.0, LinearGradientFill::from_colors(PointF::new(0.0, 0.0), PointF::new(0.0, 230.0), top, bottom).unwrap().into(), 0.0).unwrap());
    let sun = DrawingShape::from(disc(110.0, 70.0, 34.0, Some(if night { Color::from_rgb(236, 236, 250) } else { Color::from_rgb(255, 220, 90) })));
    sky.add_shape(sun.with_effects(DrawingEffects::glow(26.0, if night { Color::from_rgb(160, 170, 255) } else { Color::from_rgb(255, 170, 40) }, 1.4).unwrap()));
    let cloud = DrawingShape::from(codebrix_webgpu_animation::shapes::EllipseShape::with_fill(300.0, 60.0, 80.0, 22.0, RadialGradientFill::from_colors(PointF::new(300.0, 60.0), 80.0, Color::WHITE, Color::from_rgb(200, 210, 230)).unwrap().into()).unwrap());
    let cloud = sky.add_element(cloud.with_effects(DrawingEffects::blur(6.0).unwrap()));
    // The cloud drifts (the scene moves while the clock runs).
    let drift = crate::demo::kit::points(&[(0.0, -40.0, 0.0, crate::demo::kit::L), (5.0, 40.0, 0.0, codebrix_webgpu_animation::animation::EasingKind::SineInOut), (10.0, -40.0, 0.0, codebrix_webgpu_animation::animation::EasingKind::SineInOut)]);
    session.animations_mut().bind(cloud, codebrix_webgpu_animation::models::AnimatedProperty::Position, drift.with_loop_mode(codebrix_webgpu_animation::animation::TrackLoopMode::Loop)).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paint_override.rs
    // A group masked inside a star: a striped window.
    let mut window = DrawingGroup::new(None);
    for k in 0..6 {
        window.add(fill_rect(20.0, 250.0 + k as f32 * 16.0, 160.0, 8.0, Some(if k % 2 == 0 { Color::from_rgb(240, 90, 80) } else { Color::from_rgb(250, 230, 120) }), 0.0));
    }
    window.set_mask(Some(DrawingMask::inside(PathGeometry::star(PointF::new(100.0, 295.0), 48.0, 22.0, 5, 0.0).unwrap())));
    session.add_layer("Masked", Color::WHITE).add_shape(window);
    let text = session.add_layer("Text", Color::WHITE);
    text.add_shape(TextShape::new(if night { "Night" } else { "Day" }, 200.0, 160.0, 54.0, fonts, TextShapeOptions { color: Some(if night { Color::from_rgb(240, 240, 255) } else { Color::from_rgb(30, 40, 80) }), align: TextAlign::Left, ..Default::default() }).unwrap());
    let badge = DrawingShape::from(fill_rect(20.0, 130.0, 150.0, 34.0, Some(Color::from_rgb(250, 250, 250)), 8.0));
    text.add_shape(badge.with_effects(DrawingEffects::drop_shadow(PointF::new(4.0, 5.0), 4.0, Color::from_rgba(0, 0, 0, 140)).unwrap()));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paint_override.rs
    // The frame's look: a vignette on the ground layer (kept with effects off).
    if let Some(layer) = session.get_layer_mut("Ground") {
        let vignette = codebrix_webgpu_animation::effects::FrameVignette { center_x: 320.0, center_y: 295.0, radius_x: 380.0, radius_y: 120.0, strength: 0.6, minimum: 0.3 };
        layer.set_frame_operations(Some(codebrix_webgpu_animation::effects::DrawingFrameOperations::NONE.with_vignette(vignette).unwrap()));
    }
    session
}
```

**Watch for.**
- `add_element` returns the element's id (for binding); `add_shape` does not.
  Use `add_element` for anything you will animate.
- Each effect and mask is an offscreen group: budget them (AGENT-README.txt
  "THE COST OF EFFECTS AND MASKS").

### Draw one session three ways: as authored, as a line drawing, flat

**Also seen in.** wipe.rs (the line look wiped into the authored one)

**When you want this.** The same artwork should be shown with a different
look - a pen drawing of one line weight (optionally on paper so nearer shapes
hide lines behind them), or a flat poster with one colour per shape - for a
"sketch" mode, a print view, a reveal, without authoring the drawing twice.
Some effects should be switchable, and one layer (a logo) should never be
repainted.

**The shape.** `SessionRenderOptions::paint` takes `SessionPaint::AsAuthored`,
`SessionPaint::Line(LinePaint)` or `SessionPaint::Flat`; `effects: false` drops
glows, blurs and drop shadows; `authored_layers` lists layers drawn exactly as
authored whatever the look. The session itself never changes, so the scene
renders it three times in one frame into three target rectangles.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paint_override.rs
/// The line look of the scene's settings.
pub fn ink(width: f32, fixed: bool, paper: bool) -> LinePaint {
    let mode = if fixed { StrokeWidthMode::Fixed } else { StrokeWidthMode::ScalesWithElement };
    let paint = LinePaint::new(PathStrokeStyle::new(width, PathStrokeStyleOptions { width_mode: mode, ..Default::default() }).unwrap(), Color::from_rgb(28, 28, 40));
    if paper {
        paint.with_fill(Color::from_rgb(250, 247, 238))
    } else {
        paint
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paint_override.rs
    fn options(&self, look: usize, target: RectangleF) -> SessionRenderOptions {
        let s = &self.settings;
        let paint = match look {
            1 => SessionPaint::Line(ink(s.get("line-width"), s.on("fixed"), false)),
            2 => SessionPaint::Line(ink(s.get("line-width"), s.on("fixed"), true)),
            3 => SessionPaint::Flat,
            _ => SessionPaint::AsAuthored,
        };
        let authored_layers = if s.on("keep-logo") { vec!["Logo".to_string()] } else { Vec::new() };
        SessionRenderOptions { target: Some(target), paint, effects: s.on("effects"), authored_layers, ..Default::default() }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paint_override.rs
        for (look, p) in renders {
            let target = part(&self.frame, p.x, p.y, p.width, p.height, width, height);
            let options = self.options(look, target);
            self.drawing.render_with(scene, width, height, &options);
        }
```

**Watch for.**
- LINE leaves out pictures, sprites, noise, particles and stroke sets; text
  becomes outlined letters. FLAT turns a gradient into its average, a picture
  into the average of its pixels (worked out once per picture).
- Masks are never repainted: the masked group keeps exactly its masked outline
  in every look.
- `effects: false` keeps a layer's frame operations (the vignette here), its
  layer transition and its water; it drops a layer's surface finish.
- With a `StrokeWidthMode::Fixed` line style the whole drawing gets one line
  weight in drawing units; with the default each element's line scales with it.

**See also.** "Build a rich test drawing with gradients, effects, a mask and a
frame vignette".

### Draw one session over another with a blend mode and an opacity

**Also seen in.** wipe.rs (a multiplied second session inside a wipe)

**When you want this.** A texture - paper grain with ink on it - should be
multiplied (or screened, overlaid, added ...) over a picture, or a whole
drawing faded as one, without changing either drawing. The look is chosen
when the session is rendered.

**The shape.** Two independent sessions (here 640 x 360 drawings) are
rendered into the same `VectorScene` - the same animation layer - one after
the other with `render_with`. The second call's `SessionRenderOptions` carry
`blend` (a `SessionBlendMode`), `opacity`, `include_background` and a `target`
rectangle in canvas pixels that places the whole session into part of the
frame. The `kit::part` helper turns a box in the frame session's units into
that canvas rectangle.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/session_blend.rs
        for (p, mode) in panels {
            let target = part(&self.frame, p.x, p.y, p.width, p.height, width, height);
            match mode {
                Some(blend) => {
                    self.picture.render_with(scene, width, height, &SessionRenderOptions { target: Some(target), ..Default::default() });
                    self.texture.render_with(scene, width, height, &SessionRenderOptions { include_background: top_background, target: Some(target), blend, opacity, ..Default::default() });
                }
                None => self.texture.render_with(scene, width, height, &SessionRenderOptions { include_background: top_background, target: Some(target), opacity, ..Default::default() }),
            }
        }
```

The texture session: a `NoiseShape` for the grain, ink shapes over it, and a
small disc bound to a looping point track so the drawing moves:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/session_blend.rs
fn texture_session(fonts: &FontRegistry) -> DrawingSession {
    let mut session = create_session(640, 360, Color::from_rgb(244, 238, 226), fonts);
    let grain = NoiseShapeOptions { stops: vec![ColorStop::new(0.0, Color::from_rgba(150, 140, 125, 190)).unwrap(), ColorStop::new(0.55, Color::from_rgba(235, 228, 214, 60)).unwrap(), ColorStop::new(1.0, Color::from_rgba(255, 255, 255, 0)).unwrap()], ..Default::default() };
    session.add_layer("Grain", Color::WHITE).add_shape(NoiseShape::new(0.0, 0.0, 640.0, 360.0, DrawingNoiseKind::Gradient, 11, 0.06, grain).unwrap());
    let fonts = session.fonts().clone();
    let ink = session.add_layer("Ink", Color::BLACK);
    ink.add_shape(crate::demo::kit::disc(170.0, 180.0, 110.0, Some(Color::from_rgb(20, 20, 26))));
    ink.add_shape(fill_rect(250.0, 70.0, 180.0, 140.0, Some(Color::from_rgb(210, 50, 40)), 12.0));
    ink.add_shape(RectangleShape::with_fill(60.0, 300.0, 520.0, 34.0, LinearGradientFill::from_colors(PointF::new(60.0, 0.0), PointF::new(580.0, 0.0), Color::from_rgb(30, 60, 200), Color::from_rgb(250, 250, 250)).unwrap().into(), 6.0).unwrap());
    ink.add_shape(PathShape::with_fill_color(PathGeometry::star(PointF::new(520.0, 150.0), 80.0, 34.0, 5, 0.0).unwrap(), Color::WHITE));
    // A small ink disc travelling along the bottom (the scene moves while the clock runs).
    let traveller = ink.add_element(crate::demo::kit::disc(0.0, 0.0, 16.0, Some(Color::from_rgb(20, 20, 26))));
    ink.add_shape(TextShape::new("ink on paper", 450.0, 270.0, 38.0, &fonts, TextShapeOptions { color: Some(Color::from_rgb(16, 16, 20)), align: TextAlign::Center, ..Default::default() }).unwrap());
    let path = crate::demo::kit::points(&[(0.0, 40.0, 345.0, crate::demo::kit::L), (5.0, 600.0, 345.0, codebrix_webgpu_animation::animation::EasingKind::SineInOut), (10.0, 40.0, 345.0, codebrix_webgpu_animation::animation::EasingKind::SineInOut)]);
    session.animations_mut().bind(traveller, codebrix_webgpu_animation::models::AnimatedProperty::Position, path.with_loop_mode(codebrix_webgpu_animation::animation::TrackLoopMode::Loop)).unwrap();
    session
}
```

The helper that maps a box of the frame session to canvas pixels:

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/kit.rs
/// The canvas-pixel rectangle of a box in a frame session's units (where a second session is
/// drawn into the frame).
pub fn part(frame: &codebrix_webgpu_animation::DrawingSession, x: f32, y: f32, w: f32, h: f32, width: u32, height: u32) -> codebrix_webgpu_animation::RectangleF {
    let to_canvas = frame.calibration_transform(width, height);
    let a = to_canvas * codebrix_webgpu_animation::kurbo::Point::new(x as f64, y as f64);
    let b = to_canvas * codebrix_webgpu_animation::kurbo::Point::new((x + w) as f64, (y + h) as f64);
    codebrix_webgpu_animation::RectangleF::new(a.x as f32, a.y as f32, (b.x - a.x) as f32, (b.y - a.y) as f32)
}
```

**Watch for.**
- The blend's backdrop is what was drawn before it in the SAME scene (the same
  `AnimationLayer`); other canvas layers are not, so a 3D scene on a lower
  canvas layer does not take part in a Multiply.
- The render opacity fades the session's whole picture as one group - its
  background too when `include_background` draws it - so overlapping ink
  shapes do not show through each other. Switch the background off and the
  opacity fades only the ink and grain.
- A blended or faded session is one offscreen group; default options cost
  nothing extra.
- Blend modes can also be set on a layer (`layer.set_blend_mode`) or an element
  (`with_blend_mode`) rather than on the whole render.

**See also.** "Draw a second session into part of the frame" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Wipe between two renders with
a soft straight edge or an iris".

### Wipe between two renders with a soft straight edge or an iris

**Also seen in.** AGENT-README.txt "RENDER-TIME LOOKS" (WIPES)

**When you want this.** A transition from one drawing to another - or from a
drawing's line look to its coloured look, as if it were being coloured in -
with an edge that travels across at any angle, or a circle that opens from a
point, with a soft band where the two blend.

**The shape.** `SessionWipe::new(progress, edge, softness)` with
`WipeEdge::Line { angle_degrees }` or `WipeEdge::Circle { center }` joins any
two renders: `wipe.render(scene, area, |scene| first, |scene| second)` takes
two closures that record into the scene. The progress is the application's to
animate - here eased from the scene's time, so pausing freezes it and a seek
shows the same frame. To multiply the second session over the first,
`render_sessions` puts the second session's blend on the wipe's own group, and
the first session is drawn once underneath as well.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/wipe.rs
        let target = part(&self.frame, AREA.x, AREA.y, AREA.width, AREA.height, width, height);
        self.progress = if s.on("animate") { Easing::evaluate(EasingKind::CubicInOut, ((seconds % 5.0) / 4.0).min(1.0)) as f32 } else { s.get("progress") };
        let edge = if s.get("edge") as usize == 1 {
            WipeEdge::Circle { center: PointF::new(target.x + s.get("iris-x") * target.width, target.y + s.get("iris-y") * target.height) }
        } else {
            WipeEdge::Line { angle_degrees: s.get("angle") }
        };
        let wipe = SessionWipe::new(self.progress, edge, s.get("softness"));
        let at = |options: SessionRenderOptions| SessionRenderOptions { target: Some(target), ..options };
        let pair = s.get("pair") as usize;
        let (a, a_options, b, b_options) = match pair {
            0 => (&self.day, at(SessionRenderOptions { paint: SessionPaint::Line(ink(1.5, true, true)), ..Default::default() }), &self.day, at(SessionRenderOptions::default())),
            1 => (&self.day, at(SessionRenderOptions::default()), &self.night, at(SessionRenderOptions::default())),
            _ => (&self.day, at(SessionRenderOptions::default()), &self.night, at(SessionRenderOptions { blend: SessionBlendMode::Multiply, ..Default::default() })),
        };
        match s.get("show") as usize {
            1 => a.render_with(scene, width, height, &a_options),
            2 => {
                if pair == 2 {
                    a.render_with(scene, width, height, &a_options);
                }
                b.render_with(scene, width, height, &b_options)
            }
            // The multiplied night blends with what is UNDER the wipe (the wipe's group carries the
            // blend): the day is drawn first underneath, so the night darkens the day where the
            // edge has passed.
            _ if pair == 2 => {
                a.render_with(scene, width, height, &a_options);
                wipe.render_sessions(scene, width, height, (a, &a_options), (b, &b_options))
            }
            _ => wipe.render(scene, target, |scene| a.render_with(scene, width, height, &a_options), |scene| b.render_with(scene, width, height, &b_options)),
        }
```

**Watch for.**
- The area, the iris centre and the softness are CANVAS PIXELS (the units of
  `SessionRenderOptions::target`), so the sample computes the iris centre from
  the target rectangle; scale the softness with the canvas for the same look at
  every size.
- At progress 0 only the first render is drawn and at 1 only the second; in
  between BOTH are drawn in full.
- For an iris that closes, swap the two renders and run the progress from 1
  to 0.
- Through `render`, a mix blend inside the second closure blends against
  transparency (inside the wipe's isolated group); use `render_sessions` for a
  blended second session.
- To move between two layers of ONE session, layer transitions
  (`set_layer_transition`) remain the tool.

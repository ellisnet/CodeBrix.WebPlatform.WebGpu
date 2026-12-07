# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: sessions, layers and time

These recipes cover the frame of an application built on the Animation crate,
as the animation frontend of the GraphicsDemo sample builds it: fonts fetched
from the backend into one shared registry, scenes written as types that record
into the frame's `VectorScene` at a given time, a shared header and a kit of
short constructors, still layers built once beside a layer rebuilt each frame,
and second sessions drawn into a box of the frame with or without their own
background. They then put a whole catalogue of scenes on one timeline driven
by the canvas host's clock - wrapped in a renderer of the application's own
that takes keys, pointer input and page buttons, defines named points, holds
one scene, shows the debug overlay and reports the renderer's statistics.

The last two sections are the animation model itself: easing curves called
by hand, timelines of eased cues and markers, a playback controller scripted
as a pure state machine, keyframe tracks bound to element and layer
properties, group fades, and elements added once with time windows so that
the time alone decides what exists. Reach for this file first when you are
starting an animation, when pausing or seeking must show exactly what playing
shows, or when you are deciding how a page and a canvas share one clock.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Register fonts from backend bytes in one FontRegistry](#register-fonts-from-backend-bytes-in-one-fontregistry)
- [Write a scene as a DemoScene that records into a VectorScene at a given time](#write-a-scene-as-a-demoscene-that-records-into-a-vectorscene-at-a-given-time)
- [Give each scene a header with a shared frame session](#give-each-scene-a-header-with-a-shared-frame-session)
- [Share short shape and track constructors across scenes](#share-short-shape-and-track-constructors-across-scenes)
- [Build the still parts of a scene once and rebuild only the moving layer each frame](#build-the-still-parts-of-a-scene-once-and-rebuild-only-the-moving-layer-each-frame)
- [Draw a second session into part of the frame](#draw-a-second-session-into-part-of-the-frame)
- [Fade a whole composition, or one layer, and draw it with or without its background](#fade-a-whole-composition-or-one-layer-and-draw-it-with-or-without-its-background)
- [Put a scene catalogue on one timeline and drive it from the host's clock](#put-a-scene-catalogue-on-one-timeline-and-drive-it-from-the-hosts-clock)
- [Wrap an AnimationLayer in a canvas renderer of your own](#wrap-an-animationlayer-in-a-canvas-renderer-of-your-own)
- [Map keys on the canvas to pausing, seeking and stepping between scenes](#map-keys-on-the-canvas-to-pausing-seeking-and-stepping-between-scenes)
- [Drive playback from buttons and a scrubber on the same clock](#drive-playback-from-buttons-and-a-scrubber-on-the-same-clock)
- [Define scene starts as named points on the clock and as timeline markers](#define-scene-starts-as-named-points-on-the-clock-and-as-timeline-markers)
- [Stay on one scene by seeking the clock back after the frame](#stay-on-one-scene-by-seeking-the-clock-back-after-the-frame)
- [Hand pointer input to a scene in the frame's own units](#hand-pointer-input-to-a-scene-in-the-frames-own-units)
- [Show the debug overlay over every layer from an empty session](#show-the-debug-overlay-over-every-layer-from-an-empty-session)
- [Show the renderer's statistics and a smoothed frame cost](#show-the-renderers-statistics-and-a-smoothed-frame-cost)
- [Evaluate named easing curves, step functions and CSS cubic-bezier curves](#evaluate-named-easing-curves-step-functions-and-css-cubic-bezier-curves)
- [Lay out a timeline of eased cues and markers and drive a group from it](#lay-out-a-timeline-of-eased-cues-and-markers-and-drive-a-group-from-it)
- [Script a PlaybackController and show a clip's timecode with a DebugOverlay](#script-a-playbackcontroller-and-show-a-clips-timecode-with-a-debugoverlay)
- [Bind keyframe tracks to element properties and let set_time do the rest](#bind-keyframe-tracks-to-element-properties-and-let-set_time-do-the-rest)
- [Bind transforms to elements and to a whole layer, and outline the transformed bounds](#bind-transforms-to-elements-and-to-a-whole-layer-and-outline-the-transformed-bounds)
- [Fade elements one by one or as one group](#fade-elements-one-by-one-or-as-one-group)
- [Add elements once with time windows and let the time decide what exists](#add-elements-once-with-time-windows-and-let-the-time-decide-what-exists)

## Related blueprints

- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - what goes on the layers: gradient fills, paths drawn on and morphed, shadows, glows, transitions, noise and particles
- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - lines, paragraphs, reveals and captions drawn with the registry these recipes fill
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - cameras bound with the same tracks, masks, and safe areas for frames of several shapes
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - pictures and sprite sheets that play by the session's time
- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - the canvas host, its clock and the frame loop the animation layer runs in
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the signal the render loop feeds, the resources fetched once at start-up, and the page controls a scene declares
- [BLUEPRINTS-Animation-WipesBlendsAndLooks.md](BLUEPRINTS-Animation-WipesBlendsAndLooks.md) - rebuilding a session from the frame's time, and drawing one session over another
- [BLUEPRINTS-Animation-VectorSceneAndCoverageText.md](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md) - the low-level VectorScene a scene records into, and the renderer's statistics as read-outs
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Fonts, sessions and a framework for scenes

### Register fonts from backend bytes in one FontRegistry

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/text.rs (VARIABLE_WEIGHTS, the weights used by name)

**When you want this.** Any text drawn by the Animation crate. The crate never
uses a system font and has no fallback font: until a font is registered, making
text fails.

**The shape.** One `FontRegistry` is made and filled with font bytes fetched
through the generated `font_file_bytes(file)` call. The first font registered
is the registry's default family. A variable font is registered once per
instance with `register_font_with_variations`, each instance under its own
family name, because one registration is one instance. The registry is a shared
handle: every session gets a clone through `DrawingSessionOptions::fonts`, and
fonts registered later are seen by all of them.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
const FONT_FILES: [(&str, &str); 2] = [("roboto-regular.ttf", "Roboto"), ("opensans-regular.ttf", "Open Sans")];

/// Fetches the demo's fonts from the backend once (the generated `font_file_bytes` call),
/// registers them in FONT_FILES' order - and its decoded picture, then shows the demo.
async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        set_svg_font(bytes.clone());
        registry.register_font(bytes, None)?;
    }
    // The VARIABLE Roboto (axes wght, wdth), registered once per weight the "text" scene shows,
    // each instance under its own family name (one instance per registration).
    let variable = fonts::font_file_bytes("roboto.ttf").await.map_err(|e| format!("The variable font Roboto (roboto.ttf) could not be read from the backend: {}", e.message()))?;
    for (weight, family) in demo::text::VARIABLE_WEIGHTS {
        registry.register_font_with_variations(variable.clone(), Some(family), &[FontVariation::weight(weight)])?;
    }
```

**Watch for.**
- Register in the order you want: the first font is the default family.
- Give every instance of a variable font its own family name; "Show several
  weights of one variable font" in BLUEPRINTS-Animation-TextAndCaptions.md
  shows the list the loop reads and what is refused.
- SVG documents do not use the registry: their text uses the font bytes given
  in the SVG options (here `set_svg_font` keeps them for that).

**See also.** "Show several weights of one variable font" in
BLUEPRINTS-Animation-TextAndCaptions.md; AGENT-README.txt, "TEXT: FONTS FROM
BYTES, NEVER FROM THE SYSTEM".

### Write a scene as a DemoScene that records into a VectorScene at a given time

**Also seen in.** every file under CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ that defines a `...Scene` type

**When you want this.** An application with many separate animations - a demo
reel, a set of title cards, lessons - that should share one canvas, one clock
and one page, each written on its own and added by one line.

**The shape.** Each scene is a type behind a small trait of the application's
own. The one required drawing method, `render`, is handed the time within the
scene and the frame's `VectorScene` (the low-level scene an `AnimationLayer`
gives its closure each frame) with the canvas size, and records the scene at
that time - usually by setting a `DrawingSession`'s time and rendering it.
Nothing in a scene reads a clock, so any time can be drawn in any order. Every
other method has a default, so a plain scene writes only its name, title,
description and `render`. Scenes are written for one calibrated frame, 1280 by
720 units, whatever the canvas size.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/mod.rs
pub const FRAME_WIDTH: u32 = 1280;
/// The frame's height.
pub const FRAME_HEIGHT: u32 = 720;
/// The frame's background.
pub const BACKDROP: Color = Color::from_rgb(18, 20, 30);
/// Bright text and lines.
pub const INK: Color = Color::from_rgb(236, 236, 244);
/// Quiet text and lines.
pub const DIM: Color = Color::from_rgb(132, 138, 164);
/// The accent used for moving parts.
pub const ACCENT: Color = Color::from_rgb(255, 176, 72);
/// The top of the area below the header.
pub const CONTENT_TOP: f32 = 96.0;
```

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/mod.rs
pub trait DemoScene {
    /// The short name (the address's ?scene=).
    fn name(&self) -> &'static str;
    /// The title, shown in the header.
    fn title(&self) -> &'static str;
    /// The one-line description under the title.
    fn description(&self) -> &'static str;
    /// How long it plays, seconds.
    fn duration_seconds(&self) -> f64 {
        8.0
    }
    /// Records the scene at a time within it into the frame's scene, for a canvas of this size.
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32);
    /// The sample points a run-check reads (the "shapes" scene).
    fn checks(&self) -> Vec<SamplePoint> {
        Vec::new()
    }
    /// Named points in time of the scene's own (name, seconds into the scene) - a Lottie
    /// animation's markers - which the page defines on the host's clock as "<scene>/<name>".
    fn time_points(&self) -> Vec<(String, f64)> {
        Vec::new()
    }
    fn controls(&self) -> &'static [Control] {
        &[]
    }
    /// Takes the values of the scene's controls (called by the page after every change).
    fn apply_settings(&mut self, _settings: &Settings) {}
    /// The short legend the page shows beside the controls: what to look at.
    fn legend(&self) -> &'static [&'static str] {
        &[]
    }
    /// The scene's read-outs after the frame just recorded.
    fn readouts(&self) -> Vec<Readout> {
        Vec::new()
    }
    /// A primary-button press (a click, a finger, a pen's tip) on the canvas at a point of the
    /// frame (calibrated units, the frame being 1280 x 720), handed to the scene shown; true when
    /// the scene used it (the water scenes drop a stone there). Most scenes take no pointer input.
    fn pointer_down(&mut self, _x: f32, _y: f32) -> bool {
        false
    }
    /// Every pointer event on the canvas (down, move, up), with the map from the canvas's CSS
    /// pixels to the frame's units, handed to the scene shown (the simulated pond stirs its wave
    /// field with them). Most scenes take no pointer input.
    fn pointer_input(&mut self, _input: &CanvasInput, _to_frame: &dyn Fn(f64, f64) -> (f32, f32)) {}
    /// The renderer's statistics of the frame just drawn (the water scenes show the ripples it
    /// evaluated and skipped among their read-outs).
    fn see_stats(&mut self, _stats: &RenderStats) {}
    /// A check of the layer's own pixels of the scene's own (run by "Check the sample points"
    /// when the scene has no sample points; the "coverage-text" scene).
    fn pixel_check(&self) -> Option<PixelCheck> {
        None
    }
}

/// A pixel check of a scene: the layer's own pixels (straight RGBA, rows from the top), their
/// width and height -> the report (its first line "points=.. passed=.. failed=..").
pub type PixelCheck = Box<dyn Fn(&[u8], u32, u32) -> String>;
```

**Watch for.**
- Everything the crate draws is a function of the time and the values passed
  in (seeds included): a seek shows exactly what playing to that time shows.
  Keep scene state that way too, or say so (a simulated wave field cannot be
  rewound, and the scene that uses it says it).
- The methods beyond `render` are the application's own conventions, not the
  crate's: copy the ones you need.

**See also.** "Put a scene catalogue on one timeline and drive it from the
host's clock"; AGENT-README.txt, "THE RULE: NOTHING DRAWN READS A CLOCK" and
"THE LOW-LEVEL DOOR: VectorScene".

### Give each scene a header with a shared frame session

**Also seen in.** nearly every scene file under src/demo/ (create_frame_session, label)

**When you want this.** Several scenes with the same look - a title, a line of
description and a rule at the top, labels in the same fonts - without repeating
the session options and text shapes in each.

**The shape.** Three helpers wrap `DrawingSession::new`: a session of any size
with opaque layers, the background colour and the shared `FontRegistry`; a
whole-frame session that already holds a "Header" layer; and the header itself
as a layer of `TextShape`s and a `LineShape`, optionally on an opaque band so
it covers layers drawn beneath. A fourth adds a single-line label to a layer,
its anchor on the baseline. A scene then adds its own layers after the header.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/mod.rs
pub fn create_session(width: u32, height: u32, background: Color, fonts: &FontRegistry) -> DrawingSession {
    DrawingSession::new(DrawingSessionOptions { calibration_size: (width, height), layer_opacity: 255, background_fill_color: background, fonts: Some(fonts.clone()), ..DrawingSessionOptions::default() })
}

pub fn create_frame_session(fonts: &FontRegistry, title: &str, description: &str) -> DrawingSession {
    let mut session = create_session(FRAME_WIDTH, FRAME_HEIGHT, BACKDROP, fonts);
    add_header(&mut session, title, description, false);
    session
}

pub fn add_header(session: &mut DrawingSession, title: &str, description: &str, opaque_band: bool) {
    let fonts = session.fonts().clone();
    let header = session.add_layer("Header", INK);
    if opaque_band {
        header.add_shape(RectangleShape::new(0.0, 0.0, FRAME_WIDTH as f32, CONTENT_TOP, RectangleShapeOptions { stroke_thickness: 1.0, color: Some(BACKDROP), is_filled: true, ..Default::default() }).unwrap());
    }
    header.add_shape(TextShape::new(title, 32.0, 46.0, 30.0, &fonts, TextShapeOptions { color: Some(INK), ..TextShapeOptions::default() }).unwrap());
    header.add_shape(TextShape::new(description, 33.0, 74.0, 15.0, &fonts, TextShapeOptions { color: Some(DIM), ..TextShapeOptions::default() }).unwrap());
    header.add_shape(LineShape::new(32.0, 86.0, FRAME_WIDTH as f32 - 32.0, 86.0, LineShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 90)) }).unwrap());
}

#[allow(clippy::too_many_arguments)]
pub fn label(layer: &mut DrawingLayer, fonts: &FontRegistry, text: &str, x: f32, y: f32, size: f32, color: Color, align: TextAlign) {
    layer.add_shape(TextShape::new(text, x, y, size, fonts, TextShapeOptions { color: Some(color), align, ..TextShapeOptions::default() }).unwrap());
}
```

**Watch for.**
- `create_frame_session` leaves the header layer as the active layer: add the
  scene's own layer next before drawing anything else.
- Text positions and sizes are in calibrated units, the anchor on the
  baseline; the size is the em size.
- `add_layer` returns `&mut DrawingLayer`; take `session.fonts().clone()` first
  if you need the registry while the layer is borrowed, as `add_header` does.

**See also.** "Register fonts from backend bytes in one FontRegistry";
"Share short shape and track constructors across scenes".

### Share short shape and track constructors across scenes

**Also seen in.** most scene files under src/demo/ (`use crate::demo::kit::...`)

**When you want this.** Many scenes build the same few things - filled and
outlined rectangles, discs, rings, lines, polygons, float and point tracks from
key lists - and the crate's option structs make each call long.

**The shape.** A `kit` module of one-line functions that fill in the option
structs and unwrap, a constant for linear easing, a checkerboard helper for
showing translucency, and a function that turns a box of the frame session's
units into canvas pixels (through `calibration_transform`), for drawing a second
session into part of the frame.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/kit.rs
use codebrix_webgpu_animation::animation::{EasingKind, FloatTrack, PointTrack};
use codebrix_webgpu_animation::shapes::{CircleShape, LineShape, LineShapeOptions, PolylineShape, PolylineShapeOptions, RectangleShape, RectangleShapeOptions, ShapeOptions};
use codebrix_webgpu_animation::{Color, PointF};

pub fn fill_rect(x: f32, y: f32, w: f32, h: f32, color: Option<Color>, corner_radius: f32) -> RectangleShape {
    RectangleShape::new(x, y, w, h, RectangleShapeOptions { stroke_thickness: 1.0, color, is_filled: true, corner_radius }).unwrap()
}

/// An outlined rectangle.
pub fn outline_rect(x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Option<Color>, corner_radius: f32) -> RectangleShape {
    RectangleShape::new(x, y, w.max(0.001), h.max(0.001), RectangleShapeOptions { stroke_thickness: thickness, color, is_filled: false, corner_radius }).unwrap()
}

/// A filled circle.
pub fn disc(x: f32, y: f32, r: f32, color: Option<Color>) -> CircleShape {
    CircleShape::new(x, y, r, ShapeOptions { stroke_thickness: 1.0, color, is_filled: true }).unwrap()
}

/// An outlined circle.
pub fn ring(x: f32, y: f32, r: f32, thickness: f32, color: Option<Color>) -> CircleShape {
    CircleShape::new(x, y, r, ShapeOptions { stroke_thickness: thickness, color, is_filled: false }).unwrap()
}

/// A line.
pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Option<Color>) -> LineShape {
    LineShape::new(x1, y1, x2, y2, LineShapeOptions { stroke_thickness: thickness, color }).unwrap()
}

/// A filled closed polygon.
pub fn polygon(points: &[PointF], color: Option<Color>) -> PolylineShape {
    PolylineShape::new(points, PolylineShapeOptions { stroke_thickness: 1.0, color, is_closed: true, is_filled: true }).unwrap()
}

/// A float track from (time, value, easing) keys.
pub fn floats(keys: &[(f64, f32, EasingKind)]) -> FloatTrack {
    FloatTrack::from_keys(keys).unwrap()
}

/// A point track from (time, x, y, easing) keys.
pub fn points(keys: &[(f64, f32, f32, EasingKind)]) -> PointTrack {
    let keys: Vec<(f64, PointF, EasingKind)> = keys.iter().map(|(t, x, y, e)| (*t, PointF::new(*x, *y), *e)).collect();
    PointTrack::from_keys(&keys).unwrap()
}

/// Linear easing, for short key lists.
pub const L: EasingKind = EasingKind::Linear;
```

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/kit.rs
pub fn checkerboard(layer: &mut codebrix_webgpu_animation::models::DrawingLayer, x: f32, y: f32, w: f32, h: f32) {
    layer.add_shape(fill_rect(x, y, w, h, Some(Color::from_rgb(70, 72, 84)), 0.0));
    let mut row = 0.0;
    while row < h {
        let mut col = ((row / 20.0) as i32 % 2) as f32 * 20.0;
        while col < w {
            layer.add_shape(fill_rect(x + col, y + row, 20.0f32.min(w - col), 20.0f32.min(h - row), Some(Color::from_rgb(110, 112, 124)), 0.0));
            col += 40.0;
        }
        row += 20.0;
    }
}

pub fn part(frame: &codebrix_webgpu_animation::DrawingSession, x: f32, y: f32, w: f32, h: f32, width: u32, height: u32) -> codebrix_webgpu_animation::RectangleF {
    let to_canvas = frame.calibration_transform(width, height);
    let a = to_canvas * codebrix_webgpu_animation::kurbo::Point::new(x as f64, y as f64);
    let b = to_canvas * codebrix_webgpu_animation::kurbo::Point::new((x + w) as f64, (y + h) as f64);
    codebrix_webgpu_animation::RectangleF::new(a.x as f32, a.y as f32, (b.x - a.x) as f32, (b.y - a.y) as f32)
}
```

**Watch for.**
- The helpers `unwrap()` because the demo's values are known to be valid; the
  constructors return `Result` (an invalid size, for example), so code with
  values from outside should handle the error.
- `outline_rect` keeps width and height above zero for the same reason.
- `part` is the place to use with `SessionRenderOptions { target: Some(..), .. }`
  when a second session is drawn into a box of the frame (captions.rs and
  layout.rs do).

### Build the still parts of a scene once and rebuild only the moving layer each frame

**Also seen in.** ramps.rs, gradients.rs, text.rs, timeline.rs, noise.rs, particles.rs
(every scene that has a "Moving", "Now", "Notes" or "Dots" layer); kerning.rs,
paragraph.rs and effects_follow.rs (a measured width, a re-wrapped paragraph
and a read-out string); clip_mask.rs (the dissolve matte)

**When you want this.** Most of a frame does not change: axes, labels, panels, a
backdrop. Recording them once and clearing and refilling only the layer that
moves keeps the per-frame work to the shapes that really change, and the
renderer can keep reusing the geometry of the still layers.

**The shape.** The scene's constructor makes one `DrawingSession`, adds the
still layers and fills them, then adds an empty layer for what moves. Each frame,
`render` takes that layer with `get_layer_mut`, calls `clear()`, adds the new
shapes, sets the session's time and draws the session into the frame's
`VectorScene`. `render_with_background` draws the session's background fill too;
plain `render` leaves it out.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/easing.rs
        let mut session = create_frame_session(fonts, TITLE, DESCRIPTION);
        let graphs = session.add_layer("Graphs", DIM);
        for (i, (name, curve)) in curves.iter().enumerate() {
            let (x, y) = panel_origin(i);
            label(graphs, fonts, name, x + 8.0, y + 15.0, 11.0, INK, TextAlign::Left);
            graphs.add_shape(RectangleShape::new(x, y, PANEL_WIDTH, PANEL_HEIGHT, RectangleShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 60)), corner_radius: 6.0, ..Default::default() }).unwrap());
            for v in [0.0, 1.0] {
                graphs.add_shape(LineShape::new(x + 8.0, graph_y(y, v), x + PANEL_WIDTH - 8.0, graph_y(y, v), LineShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 70)) }).unwrap());
            }
            let points: Vec<PointF> = (0..97).map(|s| {
                let t = s as f64 / 96.0;
                PointF::new(graph_x(x, t), graph_y(y, curve(t)))
            }).collect();
            graphs.add_shape(PolylineShape::new(&points, PolylineShapeOptions { stroke_thickness: 2.0, color: Some(Color::from_rgb(120, 170, 255)), ..Default::default() }).unwrap());
        }
        session.add_layer("Dots", ACCENT);
        EasingScene { curves, session }
```

Each frame only the "Dots" layer is cleared and refilled:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/easing.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let t = ((seconds % (RUN_SECONDS + PAUSE_SECONDS)) / RUN_SECONDS).min(1.0);
        let moving = self.session.get_layer_mut("Dots").unwrap();
        moving.clear();
        for (i, (_, curve)) in self.curves.iter().enumerate() {
            let (x, y) = panel_origin(i);
            let value = curve(t);
            moving.add_shape(CircleShape::new(graph_x(x, t), graph_y(y, value), 3.5, ShapeOptions { stroke_thickness: 1.0, color: Some(ACCENT), is_filled: true }).unwrap());
            let track_y = y + PANEL_HEIGHT - 9.0;
            moving.add_shape(LineShape::new(x + 8.0, track_y, x + PANEL_WIDTH - 8.0, track_y, LineShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 60)) }).unwrap());
            moving.add_shape(CircleShape::new(Easing::lerp_f32(x + 10.0, x + PANEL_WIDTH - 10.0, value), track_y, 4.0, ShapeOptions { stroke_thickness: 1.0, color: Some(INK), is_filled: true }).unwrap());
        }
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.**
- A layer drawn as part of a canvas leaves the session's background out by
  default: call `render_with_background` (or `render_with` with
  `include_background: true`) when the scene should paint its own backdrop.
- The time comes from the `seconds` the scene is handed, never from a clock of
  its own, so pausing and seeking the host's clock show exactly the same frame.
- Layer order is the order the layers were added: add the per-frame layer in
  the constructor at the depth it should draw at, even though it starts empty.

**See also.** "Write a scene as a DemoScene that records into a VectorScene at a
given time"; "Give each scene a header with a shared frame session"; the
AGENT-README sections THE RULE: NOTHING DRAWN READS A CLOCK and DRAWING ON THE
PAGE.

### Draw a second session into part of the frame

**Also seen in.** kit.rs (`part`, the helper this uses)

**When you want this.** Part of the frame is its own picture with its own
calibration size - a "video" below a header, a panel with its own coordinate
system. A second `DrawingSession` renders into a target rectangle of the
canvas.

**The shape.** The header session renders the whole frame with its
background; the second session gets the same time and renders with
`SessionRenderOptions { include_background: true, target: Some(rect) }`. The
target rectangle is in canvas pixels, computed from the header session's
calibration transform by the shared `part` helper.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/captions.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.header.set_time(seconds);
        self.header.render_with_background(scene, width, height);
        self.session.set_time(seconds);
        let target = crate::demo::kit::part(&self.header, 0.0, CONTENT_TOP, FRAME_WIDTH as f32, FRAME_HEIGHT as f32 - CONTENT_TOP, width, height);
        self.session.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(target), ..Default::default() });
    }
```

**See also.** "Give each scene a header with a shared frame session".

### Fade a whole composition, or one layer, and draw it with or without its background

**Also seen in.** transforms.rs, motion_blur.rs (a session drawn without its
background over a checkerboard)

**When you want this.** A whole picture fades in and out as one, or a single
layer of it (a caption) blinks on its own. Over an opaque background the fade
goes to and from that colour; drawn without the background it becomes
transparency and whatever is below shows through.

**The shape.** The composition is its own `DrawingSession` with its own
calibration size. `session.set_opacity` fades every layer as ONE group over the
background fill (which is not faded); `layer.set_opacity` fades one layer as its
own group. Each frame the composition is drawn into a box of the frame with
`render_with` and `SessionRenderOptions { include_background, target }`, where
`target` is the box in canvas pixels, worked out from the frame session's
`calibration_transform`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fade.rs
        let mut composition = create_session(BOX_WIDTH as u32, BOX_HEIGHT as u32, Color::BLACK, fonts);
        composition.add_layer("Sky", Color::BLACK);
        let sky = LinearGradientFill::new(
            PointF::new(0.0, 0.0),
            PointF::new(0.0, BOX_HEIGHT),
            &[ColorStop::new(0.0, Color::from_rgb(30, 40, 110)).unwrap(), ColorStop::new(0.7, Color::from_rgb(200, 90, 120)).unwrap(), ColorStop::new(1.0, Color::from_rgb(255, 190, 120)).unwrap()],
            GradientSpread::Pad,
        )
        .unwrap();
        composition.draw_shape(RectangleShape::with_fill(0.0, 0.0, BOX_WIDTH, BOX_HEIGHT, sky.into(), 0.0).unwrap());
        composition.add_layer("Shapes", Color::WHITE);
        let sun = RadialGradientFill::from_colors(PointF::new(250.0, 270.0), 150.0, Color::from_rgb(255, 250, 220), Color::from_rgb(255, 140, 60)).unwrap();
        composition.draw_shape(CircleShape::with_fill(280.0, 300.0, 120.0, sun.into()).unwrap());
        composition.draw_circle(120.0, 120.0, 40.0, None, Some(Color::from_rgb(240, 240, 255)), true).unwrap();
        composition.draw_rectangle(380.0, 380.0, 140.0, 80.0, None, Some(Color::from_rgb(40, 30, 60)), true, 12.0).unwrap();
        composition.add_layer("Caption", Color::WHITE);
        composition.draw_text("Fade in, hold, fade out", BOX_WIDTH / 2.0, 470.0, 30.0, TextShapeOptions { color: Some(Color::WHITE), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap();
```

The session's `draw_*` calls add to the ACTIVE layer, which is the layer added
last. Each frame the opacities are set (the curve is in "Evaluate named easing
curves, step functions and CSS cubic-bezier curves"), the frame is drawn, then
the composition twice:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fade.rs
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);

        // The composition in its two boxes, in canvas pixels.
        let to_canvas = self.frame.calibration_transform(width, height);
        let part = |x: f32| {
            let a = to_canvas * kurbo_point(x, BOX_Y);
            let b = to_canvas * kurbo_point(x + BOX_WIDTH, BOX_Y + BOX_HEIGHT);
            RectangleF::new(a.x as f32, a.y as f32, (b.x - a.x) as f32, (b.y - a.y) as f32)
        };
        self.composition.set_time(seconds);
        self.composition.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(part(LEFT_X)), ..Default::default() });
        self.composition.render_with(scene, width, height, &SessionRenderOptions { include_background: false, target: Some(part(RIGHT_X)), ..Default::default() });
    }
}

fn kurbo_point(x: f32, y: f32) -> codebrix_webgpu_animation::kurbo::Point {
    codebrix_webgpu_animation::kurbo::Point::new(x as f64, y as f64)
}
```

**Watch for.**
- The same session can be rendered more than once into one frame, with
  different options each time - no copy and no read-back of pixels.
- Groups composite in linear light, so a half-faded colour over another looks a
  little lighter than plain sRGB arithmetic would give.
- Write every `SessionRenderOptions` literal with `..Default::default()`: the
  struct gains fields over time.
- `kurbo` comes re-exported from the animation crate; do not name it in the
  frontend's own Cargo.toml.

**See also.** The shared `part` helper in kit.rs does the same box calculation
for every scene that draws a second session; the AGENT-README sections
GRADIENTS AND FADES and DRAWING ON THE PAGE.

## One clock for a whole reel

### Put a scene catalogue on one timeline and drive it from the host's clock

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs (the layer closure)

**When you want this.** Many scenes played one after another as one reel that
loops, can be paused, sought and stepped through, and whose current scene the
page always knows.

**The shape.** A list of (name, constructor) pairs is the one registration
point. The catalogue builds each scene with the shared fonts, records where each
starts, and makes an `AnimationTimeline` of the whole length with one cue per
scene. `at(seconds)` turns a catalogue time into (scene index, time within the
scene). On the page, the `AnimationLayer`'s closure seeks a
`PlaybackController` (made from the timeline, looping) to the frame's time
modulo the length, finds the scene and calls its `render` - so the host's
clock is the only clock: pausing it stops everything, seeking it shows that
moment.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/mod.rs
/// The scenes in order, each with its start on the catalogue's timeline.
pub struct SceneCatalog {
    pub scenes: Vec<Box<dyn DemoScene>>,
    starts: Vec<f64>,
    pub total_seconds: f64,
    pub timeline: AnimationTimeline,
}

/// Makes a scene with the demo's fonts.
pub type SceneFactory = fn(&FontRegistry) -> Box<dyn DemoScene>;

pub const REGISTRATIONS: [(&str, SceneFactory); ...] = [
    ("easing", |f| Box::new(easing::EasingScene::new(f))),
    ("ramps", |f| Box::new(ramps::ColorRampScene::new(f))),
    ("gradients", |f| Box::new(gradients::GradientScene::new(f))),
    // ...
    ("coverage-text", |f| Box::new(coverage_text::CoverageTextScene::new(f))),
];
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/mod.rs
impl SceneCatalog {
    pub fn new(fonts: &FontRegistry) -> SceneCatalog {
        let mut scenes = Vec::new();
        let mut starts = Vec::new();
        let mut start = 0.0;
        for (_, create) in REGISTRATIONS {
            let scene = create(fonts);
            starts.push(start);
            start += scene.duration_seconds();
            scenes.push(scene);
        }
        let mut timeline = AnimationTimeline::new(start, 30.0).unwrap();
        for (i, scene) in scenes.iter().enumerate() {
            timeline.add_cue(scene.name(), starts[i], starts[i] + scene.duration_seconds(), EasingKind::Linear).unwrap();
        }
        SceneCatalog { scenes, starts, total_seconds: start, timeline }
    }

    /// Where a scene starts.
    pub fn start_of(&self, index: usize) -> f64 {
        self.starts[index.min(self.starts.len() - 1)]
    }

    /// The scene at a catalogue time and the time within it.
    pub fn at(&self, seconds: f64) -> (usize, f64) {
        let seconds = seconds.clamp(0.0, self.total_seconds);
        let mut index = self.scenes.len() - 1;
        while index > 0 && self.starts[index] > seconds {
            index -= 1;
        }
        (index, (seconds - self.starts[index]).min(self.scenes[index].duration_seconds()))
    }

    /// The index of a scene by name.
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.scenes.iter().position(|s| s.name() == name)
    }
}
```

The page makes the playback controller once and seeks it each frame:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let state = use_hook(|| {
        let catalog = SceneCatalog::new(&fonts);
        let mut playback = PlaybackController::new(catalog.timeline.clone());
        playback.set_is_looping(true);
        playback.play();
        let settings = catalog.scenes.iter().map(|s| Settings::from_controls(s.controls())).collect();
        Rc::new(RefCell::new(DemoState { catalog, playback, index: 0, local: 0.0, settings, readouts: Vec::new(), hold: None, reseek: None }))
    });
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let inner = AnimationLayer::new(move |frame, scene| {
            let mut s = scenes.borrow_mut();
            let total = s.catalog.total_seconds;
            // THE CATALOGUE IS ON THE HOST'S CLOCK: the playback follows the frame's time.
            s.playback.seek(frame.info.time % total);
            let now = s.playback.time();
            let (mut index, mut local) = s.catalog.at(now);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
            s.index = index;
            s.local = local;
            s.catalog.scenes[index].render(local, scene, frame.info.width, frame.info.height);
            s.readouts = s.catalog.scenes[index].readouts();
            if show_overlay.get() {
                overlay_session.set_time(s.playback.time());
                overlay_session.render(scene, frame.info.width, frame.info.height);
            }
        });
```

**Watch for.**
- Seek the controller to `frame.info.time`; do not add up `frame.info.delta`.
  The first frame, the frame after a seek and the frame after a resume have
  delta 0, so a time built from deltas misses every seek.
- The timeline's frame rate (30 here) is what `format_timecode` and the debug
  overlay count frames in; it does not limit how often the canvas draws.
- The state is shared between the layer closure and the page through
  `Rc<RefCell<...>>`; keep each borrow short, as the closure and the event
  handlers run at different moments on the one thread.

**See also.** "Define scene starts as named points on the clock and as
timeline markers"; AGENT-README.txt, "THE ANIMATION MODEL" (timelines, cues,
the playback controller).

### Wrap an AnimationLayer in a canvas renderer of your own

**Also seen in.** CodeBrix.WebPlatform.WebGpu/AGENT-README.txt, "PUTTING IT ON A CANVAS" (the plain AnimationLayer)

**When you want this.** The animation layer must do more than draw: take keys,
hand pointer input to the scene shown, count GPU errors, publish statistics to
the page each frame, or seek the clock after a frame.

**The shape.** `AnimationLayer` is itself a `CanvasRenderer`. The application
keeps one inside a struct of its own, keeps its `control()` handle beside it,
and implements `CanvasRenderer` by passing `prepare`, `resize` and `render` on
to it and adding what it needs around them. The struct also holds the shared
state, the host's `CanvasClock` and a Dioxus `Signal` it writes for the page.
The layer goes into the canvas through `RendererHandle::new`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// The catalogue as a canvas layer: the AnimationLayer, plus the keys and the page's read-out.
struct DemoLayer {
    inner: AnimationLayer,
    control: AnimationLayerControl,
    state: Rc<RefCell<DemoState>>,
    clock: CanvasClock,
    view: Signal<DemoView>,
    errors: Option<GpuErrorSubscription>,
    shift: bool,
    overlay: Rc<Cell<bool>>,
    /// The page clock at the last frame (for the frame interval read-out only; nothing drawn
    /// depends on it).
    last_frame_ms: Option<f64>,
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
impl CanvasRenderer for DemoLayer {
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
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let control = inner.control();
        let layer = DemoLayer { inner, control: control.clone(), state: state.clone(), clock: clock.clone(), view, errors: None, shift: false, overlay: overlay_on.clone(), last_frame_ms: None };
```

**Watch for.** Take `control()` before the layer is moved into its wrapper; the
control handle is a clone the page keeps for the statistics and the pixel
check.

**See also.** "Feed the page a signal from the render loop" in
BLUEPRINTS-ApplicationAndBuild.md; "Map keys on the canvas to pausing, seeking
and stepping between scenes".

### Map keys on the canvas to pausing, seeking and stepping between scenes

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics (keys on the canvas)

**When you want this.** A player for an animation: Space to pause and play,
arrows to seek, a modifier with the arrows to jump between parts, Home to start
again, a key for a debug overlay.

**The shape.** The canvas host hands key and pointer input to each layer's
`input` method once the canvas has the focus (a press on it gives it the focus;
while it has it the arrows and Space do not scroll the page). The layer matches
`CanvasInput::KeyDown { key, .. }`, remembers Shift itself from `KeyDown` and
`KeyUp`, and acts on the host's `CanvasClock`: `toggle()`, `seek(seconds)`,
`resume()`. A scene step finds the scene at the clock's time and seeks to the
start of the next or previous one; pressing back more than half a second into a
scene goes to its start first.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// Seeks the host clock to a catalogue time (so the frame's time IS the catalogue time again).
fn seek(clock: &CanvasClock, total: f64, seconds: f64) {
    clock.seek(seconds.clamp(0.0, total - 1e-6));
}

fn scene_step(clock: &CanvasClock, state: &mut DemoState, forward: bool) {
    let total = state.catalog.total_seconds;
    let now = clock.elapsed() % total;
    let (index, local) = state.catalog.at(now);
    let count = state.catalog.scenes.len();
    let target = if forward {
        (index + 1) % count
    } else if local > 0.5 {
        index
    } else {
        (index + count - 1) % count
    };
    if state.hold.is_some() {
        state.hold = Some(target);
    }
    seek(clock, total, state.catalog.start_of(target));
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    fn input(&mut self, input: &CanvasInput) {
        let mut state = self.state.borrow_mut();
        let total = state.catalog.total_seconds;
        match input {
            CanvasInput::KeyDown { key, .. } => match key.as_str() {
                "Shift" => self.shift = true,
                " " => {
                    self.clock.toggle();
                }
                "ArrowLeft" if self.shift => scene_step(&self.clock, &mut state, false),
                "ArrowRight" if self.shift => scene_step(&self.clock, &mut state, true),
                "ArrowLeft" => seek(&self.clock, total, (self.clock.elapsed() % total) - 1.0),
                "ArrowRight" => seek(&self.clock, total, (self.clock.elapsed() % total) + 1.0),
                "Home" => {
                    seek(&self.clock, total, 0.0);
                    self.clock.resume();
                }
                "d" | "D" => self.overlay.set(!self.overlay.get()),
                _ => {}
            },
            CanvasInput::KeyUp { key, .. } if key == "Shift" => self.shift = false,
            _ => {}
        }
```

**Watch for.**
- Match every `CanvasInput` variant with `..`: the variants carry more fields
  (code, repeat, modifiers) and may gain more.
- `clock.elapsed()` keeps growing past the catalogue's end while it loops; take
  it modulo the length before working out the scene, and clamp seeks just
  below the end.
- Tell the visitor the keys in the canvas's `label` (its accessible name) and
  give every key a button too, so nothing is keyboard-only or canvas-only.

**See also.** "Drive playback from buttons and a scrubber on the same clock";
AGENT-README.txt, "THE CANVAS HOST" and the input section.

### Drive playback from buttons and a scrubber on the same clock

**When you want this.** Page controls beside the canvas that do what the keys
do - pause, previous, next, restart - and a slider to scrub within the scene
shown, all acting on the one clock the canvas draws from.

**The shape.** Each handler clones the `CanvasClock` (a shared handle) and
calls `toggle`, `seek` or `resume` on it; the scene steps reuse the same
`scene_step` the keys use. The scrubber is a range input from 0 to the scene's
length whose value is the scene time from the page's view; its `oninput`
seeks the clock to the scene's start plus the value. The button captions follow
the view (`Pause the clock` / `Resume the clock`).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let total = state.borrow().catalog.total_seconds;
    let toggle = {
        let clock = clock.clone();
        move |_| {
            clock.toggle();
        }
    };
    let step = |forward: bool| {
        let clock = clock.clone();
        let state = state.clone();
        move |_| scene_step(&clock, &mut state.borrow_mut(), forward)
    };
    let restart = {
        let clock = clock.clone();
        move |_| {
            seek(&clock, total, 0.0);
            clock.resume();
        }
    };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let scrub = {
        let clock = clock.clone();
        move |event: Event<FormData>| {
            if let Ok(value) = event.value().parse::<f64>() {
                seek(&clock, total, scene_start + value.clamp(0.0, duration));
            }
        }
    };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        div { class: "flex flex-wrap gap-3",
            button { id: "demo-clock-toggle", class: "{button}", onclick: toggle, if v.paused { "Resume the clock" } else { "Pause the clock" } }
            button { id: "demo-previous", class: "{button}", onclick: step(false), "Previous scene (Shift+Left)" }
            button { id: "demo-next", class: "{button}", onclick: step(true), "Next scene (Shift+Right)" }
            button { id: "demo-restart", class: "{button}", onclick: restart, "Start again (Home)" }
            button { id: "demo-overlay-toggle", class: "{button}", onclick: toggle_overlay, if v.overlay { "Hide the debug overlay (D)" } else { "Show the debug overlay (D)" } }
            button { id: "shapes-check-run", class: "{button}", onclick: run_checks, "Check the sample points" }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
                label { class: "flex items-center gap-2",
                    "Scene time"
                    input { id: "demo-scrub", class: "w-72 accent-sky-400", r#type: "range", min: "0", max: "{duration}", step: "0.01", value: "{v.local}", oninput: scrub }
                    span { id: "demo-scrub-value", class: "w-14 font-mono text-white", "{v.local:.2}" }
                }
```

**Watch for.**
- Pass the page's clock to the canvas (`clock: clock.clone()`): a canvas
  without one has a clock of its own that the page's seeks never reach.
- While paused, frames are still drawn (delta 0), so a seek on a paused clock
  shows the new time at once.

**See also.** "Map keys on the canvas to pausing, seeking and stepping between
scenes".

### Define scene starts as named points on the clock and as timeline markers

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_files.rs (a Lottie file's markers as time points)

**When you want this.** Buttons, layers and a debug overlay should all refer to
the same moments - "the title comes in", "scene three starts" - by name, with
the time written down once.

**The shape.** `clock.define_point(name, seconds)` defines (or moves) a named
point on the host clock's timeline; `clock.points()` returns them, and
`timeline.add_marker_at_point(label, &points, name)` puts a marker on an
`AnimationTimeline` at a named point. The page defines one point per scene start
and one per point a scene declares itself (a Lottie file's markers, named
"<scene>/<marker>"). A scene button then seeks to its point by name, falling
back to the catalogue's own start.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let (layers, control) = use_hook(|| {
        // NAMED POINTS ON THE HOST'S CLOCK: each scene's start, defined once; the scene buttons
        // seek to them by name and the catalogue's timeline carries them as markers.
        {
            let mut s = state.borrow_mut();
            for i in 0..s.catalog.scenes.len() {
                let name = s.catalog.scenes[i].name();
                clock.define_point(name, s.catalog.start_of(i));
                let points = clock.points();
                let _ = s.catalog.timeline.add_marker_at_point(&format!("{name} starts"), &points, name);
            }
            // A scene's own named points (the Lottie scenes' markers), as "<scene>/<marker>".
            for i in 0..s.catalog.scenes.len() {
                let (name, start) = (s.catalog.scenes[i].name(), s.catalog.start_of(i));
                for (point, seconds) in s.catalog.scenes[i].time_points() {
                    let point = format!("{name}/{point}");
                    clock.define_point(&point, start + seconds);
                    let points = clock.points();
                    let _ = s.catalog.timeline.add_marker_at_point(&point, &points, &point);
                }
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
                    onclick: {
                        let clock = clock.clone();
                        let state = state.clone();
                        move |_| {
                            let start = clock.points().time(name).unwrap_or_else(|| state.borrow().catalog.start_of(i));
                            {
                                let mut s = state.borrow_mut();
                                if s.hold.is_some() {
                                    s.hold = Some(i);
                                }
                            }
                            seek(&clock, total, start)
                        }
                    },
```

The scene's own points also become buttons in the scene panel:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
                for (point, seconds) in points {
                    button {
                        key: "{scene_name}-{point}",
                        id: "point-{scene_name}-{slug(&point)}",
                        class: "{button}",
                        onclick: {
                            let clock = clock.clone();
                            move |_| seek(&clock, total, scene_start + seconds)
                        },
                        "{point}"
                    }
                }
```

**Watch for.**
- Inside a layer, read points from the frame: `frame.point_time(name)`,
  `since_point`, `point_reached`, and `point_crossed` (true in the one frame
  whose clock step reaches the point - a seek back crosses nothing).
- A name that is not defined gives `None` and `false`; check
  `frame.points.contains(name)` where a misspelt name must not pass silently.
- Element ids must be safe; the page turns a point's name into one with a small
  `slug` function.

**See also.** AGENT-README.txt, "THE CLOCK (CanvasClock)", "NAMED POINTS IN
TIME".

### Stay on one scene by seeking the clock back after the frame

**When you want this.** A looping reel where the visitor can say "stay on this
part" - to study one scene, to tune its controls - without a second clock or a
second mode of playback.

**The shape.** The shared state holds the scene to hold, if any. In the layer
closure, when the clock has run past the held scene the scene's own time is
wrapped with `rem_euclid` and the held scene is drawn anyway; the closure
records the clock time to go back to. The wrapping renderer seeks the clock
there after the frame. A button toggles the hold on the scene being shown, and
the scene buttons move the hold with them.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
            // "Stay on this scene": past its end the held scene starts again (the layer seeks
            // the clock back after the frame).
            if let Some(held) = s.hold {
                if index != held {
                    let (start, duration) = (s.catalog.start_of(held), s.catalog.scenes[held].duration_seconds());
                    local = (now - start).rem_euclid(duration);
                    index = held;
                    s.reseek = Some(start + local);
                }
            }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        self.inner.render(frame);
        // The held scene came to its end: the clock goes back to its start (the frame just drawn
        // already showed the held scene).
        if let Some(seconds) = self.state.borrow_mut().reseek.take() {
            self.clock.seek(seconds);
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let toggle_hold = {
        let state = state.clone();
        move |_| {
            let mut s = state.borrow_mut();
            s.hold = if s.hold.is_some() { None } else { Some(s.index) };
            drop(s);
            revision += 1;
        }
    };
```

**Watch for.**
- Seek after the frame, not inside the closure: the frame being drawn already
  shows the held scene, and the clock is moved for the next one.
- The page's own markup does not re-read the shared `Rc<RefCell<...>>` by
  itself; the toggle bumps a `revision` signal so the component re-renders.

**See also.** "Re-render markup that reads shared RefCell state by bumping a
revision signal" in BLUEPRINTS-ApplicationAndBuild.md; "Drive playback from
buttons and a scrubber on the same clock".

### Hand pointer input to a scene in the frame's own units

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs, simulated_pond.rs (the scenes that use it)

**When you want this.** A scene drawn in calibrated units (1280 by 720 here)
must react to clicks or drags - drop a stone where the visitor clicks, stir
water where the pointer moves.

**The shape.** Pointer positions arrive in the canvas's CSS pixels. The page
reads the canvas element's client size, asks
`CanvasCalibration::get_drawing_rect` where the calibrated frame lies inside
it (letterboxed, keeping the aspect), and builds a closure that maps CSS pixels
to frame units. Every pointer event goes to the scene with that closure; a
primary-button press goes to the scene as one point of the frame as well.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        // Every pointer event also goes to the scene shown, with the map to the frame's units; a
        // press of the primary button besides as a point of the frame (the water scenes drop a
        // stone there; most scenes ignore both).
        if matches!(input, CanvasInput::PointerDown { .. } | CanvasInput::PointerMove { .. } | CanvasInput::PointerUp { .. }) {
            let (width, height) = canvas_css_size();
            let rect = CanvasCalibration::get_drawing_rect(width, height, (FRAME_WIDTH, FRAME_HEIGHT));
            if rect.width > 0.0 && rect.height > 0.0 {
                let to_frame = |x: f64, y: f64| ((x as f32 - rect.x) * FRAME_WIDTH as f32 / rect.width, (y as f32 - rect.y) * FRAME_HEIGHT as f32 / rect.height);
                let index = state.index;
                let scene = &mut state.catalog.scenes[index];
                scene.pointer_input(input, &to_frame);
                if let CanvasInput::PointerDown { x, y, button: PointerButton::Primary, .. } = input {
                    let (fx, fy) = to_frame(*x, *y);
                    scene.pointer_down(fx, fy);
                }
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// The canvas's size in CSS pixels (the element's client size; the frame's size if it is not
/// found), for turning a pointer's position into the frame's units.
fn canvas_css_size() -> (f32, f32) {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("animation-canvas"))
        .map(|e| (e.client_width() as f32, e.client_height() as f32))
        .filter(|(w, h)| *w > 0.0 && *h > 0.0)
        .unwrap_or((FRAME_WIDTH as f32, FRAME_HEIGHT as f32))
}
```

**Watch for.**
- Use the element's client size (CSS pixels), not the surface's pixel size:
  the pointer's coordinates are CSS pixels.
- `PointerButton::Primary` covers the left mouse button, a finger and a pen's
  tip alike.
- The element lookup needs the web-sys `Document`, `Element` and `Window`
  features.

**See also.** "Write a scene as a DemoScene that records into a VectorScene at
a given time" (`pointer_down`, `pointer_input`).

### Show the debug overlay over every layer from an empty session

**When you want this.** While building an animation you want the timecode, the
frame number and the active cues drawn on the canvas itself, in a corner, over
everything - and switched on and off with a key.

**The shape.** A `DebugOverlay` is made with the font registry and the
catalogue's timeline, set to show cues in the bottom-right corner, and given to
an otherwise empty `DrawingSession`. In the layer closure, after the scene has
rendered, that session's time is set to the playback time and it renders into
the same `VectorScene`, so the overlay is drawn last. A shared `Cell<bool>`,
flipped by the D key and a button, says whether to draw it.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let mut overlay_session = DrawingSession::default();
        let mut overlay = DebugOverlay::new(Some(fonts.clone()), Some(state.borrow().catalog.timeline.clone()));
        overlay.show_cues = true;
        overlay.corner = DebugOverlayCorner::BottomRight;
        overlay_session.set_debug_overlay(Some(overlay));
        let show_overlay = overlay_on.clone();
    // ...
            if show_overlay.get() {
                overlay_session.set_time(s.playback.time());
                overlay_session.render(scene, frame.info.width, frame.info.height);
            }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let toggle_overlay = {
        let overlay_on = overlay_on.clone();
        move |_| overlay_on.set(!overlay_on.get())
    };
```

**Watch for.**
- The overlay draws in output pixels, last over its session; with no usable
  font it draws nothing rather than failing.
- Each overlay line is shaped only when its text changes, so leaving it on
  costs little.

**See also.** AGENT-README.txt, "THE DEBUG OVERLAY".

### Show the renderer's statistics and a smoothed frame cost

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs (see_stats)

**When you want this.** You want to see what the 2D renderer did in the last
frame - draws, culled shapes, cache hits, draw calls, passes, uploads, stroke
and checkpoint counters - and what it cost on the CPU, while you build a scene.

**The shape.** `AnimationLayerControl::stats()` returns the last frame's
`RenderStats`. The layer hands them to the scene shown (`see_stats`), copies
them into the page's view, and smooths `cpu_ms()` (record, build and encode
time added) over many frames. It also measures the interval between frames
with `performance.now()` - a measurement only, nothing drawn depends on it. The
page prints the counters in monospace lines.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let stats = self.control.stats();
        // The scene sees the frame's statistics (the water scenes' ripple counters), then its
        // read-outs are taken again.
        {
            let mut state = self.state.borrow_mut();
            let index = state.index;
            state.catalog.scenes[index].see_stats(&stats);
            state.readouts = state.catalog.scenes[index].readouts();
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        view.cpu_ms_smoothed = if view.cpu_ms_smoothed == 0.0 { stats.cpu_ms() } else { 0.9 * view.cpu_ms_smoothed + 0.1 * stats.cpu_ms() };
        // The frame interval (measurement only): the page's clock between two frames.
        if let Some(now) = web_sys::window().and_then(|w| w.performance()).map(|p| p.now()) {
            if let Some(last) = self.last_frame_ms {
                let interval = now - last;
                view.frame_ms_smoothed = if view.frame_ms_smoothed == 0.0 { interval } else { 0.95 * view.frame_ms_smoothed + 0.05 * interval };
            }
            self.last_frame_ms = Some(now);
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
            p { id: "demo-stats", class: "mt-1 font-mono text-xs text-slate-400 break-all",
                "draws={stats.draws} culled={stats.culled} cache_hits={stats.cache_hits} cache_misses={stats.cache_misses} cached={stats.cached} fill_batches={stats.fill_batches} draw_calls={stats.draw_calls} passes={stats.passes} offscreen={stats.offscreen} folded={stats.folded} backdrop_copies={stats.backdrop_copies} vertices={stats.vertices} unsupported={stats.unsupported}"
            }
```

**Watch for.**
- Browsers coarsen `performance.now()`, so one frame's timing says little:
  read an average over many frames, as the smoothing here does.
- The CPU timings do not include the GPU's own time or the other layers of the
  canvas. GPU time is a separate opt-in (`control.set_gpu_timing(true)`, with
  the device feature for timestamp queries).
- Before the layer is prepared every counter is 0.
- `performance` needs the web-sys `Performance` feature (named in Cargo.toml).

**See also.** AGENT-README.txt, "PUTTING IT ON A CANVAS" (RenderStats) and
"WHAT THE RENDERER DOES AND COSTS".

## Easing, timelines and playback

### Evaluate named easing curves, step functions and CSS cubic-bezier curves

**Also seen in.** fade.rs (Easing::cubic_out, cubic_in, steps), ramps.rs and text.rs
(Easing::sine_in_out), timeline.rs (EasingKind on cues)

**When you want this.** You want to shape a value over time by hand - a dot along
a graph, an opacity, a sweep - with the same curves the tracks and cues use: the
named `EasingKind` curves, a staircase of `steps`, or one of the CSS keyword
curves (`ease`, `ease-in`, `ease-out`, `ease-in-out`).

**The shape.** `EasingKind::ALL` lists every named curve; `Easing::get_function`
turns a kind into a plain `fn(f64) -> f64`. `Easing::steps(t, count, position)`
returns an `Option` (it refuses a bad count). The CSS keyword curves are
constants on `CubicBezierEasing` with an `evaluate` method. `Easing::lerp_f32`
maps a fraction onto a range of `f32` units.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/easing.rs
type Curve = Box<dyn Fn(f64) -> f64>;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/easing.rs
        let mut curves: Vec<(String, Curve)> = Vec::new();
        for kind in EasingKind::ALL {
            curves.push((kind.name().to_string(), Box::new(Easing::get_function(kind))));
        }
        curves.push(("Steps(4, End)".to_string(), Box::new(|t| Easing::steps(t, 4, StepPosition::End).unwrap())));
        curves.push(("Steps(4, Start)".to_string(), Box::new(|t| Easing::steps(t, 4, StepPosition::Start).unwrap())));
        curves.push(("Steps(3, Both)".to_string(), Box::new(|t| Easing::steps(t, 3, StepPosition::Both).unwrap())));
        curves.push(("CSS ease".to_string(), Box::new(|t| CubicBezierEasing::EASE.evaluate(t))));
        curves.push(("CSS ease-in".to_string(), Box::new(|t| CubicBezierEasing::EASE_IN.evaluate(t))));
        curves.push(("CSS ease-out".to_string(), Box::new(|t| CubicBezierEasing::EASE_OUT.evaluate(t))));
        curves.push(("CSS ease-in-out".to_string(), Box::new(|t| CubicBezierEasing::EASE_IN_OUT.evaluate(t))));
```

`Easing::lerp_f32` places a value between two coordinates; the graph's y axis
runs from a little below 0 to a little above 1, so overshooting curves (BackOut,
ElasticOut) stay on the panel:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/easing.rs
fn graph_x(panel_x: f32, t: f64) -> f32 {
    Easing::lerp_f32(panel_x + 10.0, panel_x + PANEL_WIDTH - 10.0, t)
}

fn graph_y(panel_y: f32, value: f64) -> f32 {
    let top = panel_y + 22.0;
    let bottom = panel_y + PANEL_HEIGHT - 18.0;
    Easing::lerp_f32(bottom, top, (value - GRAPH_LOW) / (GRAPH_HIGH - GRAPH_LOW))
}
```

A curve can also be called directly by name - here a fade in, a hold and a fade
out, and a two-step blink:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/fade.rs
        let opacity = if seconds < 2.0 {
            Easing::cubic_out(seconds / 2.0)
        } else if seconds < 5.0 {
            1.0
        } else {
            Easing::cubic_in(1.0 - ((seconds - 5.0) / 2.0))
        };
        self.composition.set_opacity(opacity as f32);
        // A two-step blink of the caption layer alone.
        let blink = 1.0 - (0.75 * Easing::steps((seconds % 1.2) / 1.2, 2, StepPosition::End).unwrap_or(0.0) as f32);
        self.composition.get_layer_mut("Caption").unwrap().set_opacity(blink);
```

**Watch for.**
- Some curves (BackOut, ElasticOut) pass 1 on the way; clamp the result where a
  value above 1 would be wrong (an opacity, a bar's width).
- A curve of your own outside the CSS keywords is
  `CubicBezierEasing::new(x1, y1, x2, y2)`, a `const fn`: in a `const` a curve
  outside its rule is a build error.

**See also.** "Bind keyframe tracks to element properties and let set_time do the
rest" (easing per keyframe segment); "Lay out a timeline of eased cues and
markers and drive a group from it".

### Lay out a timeline of eased cues and markers and drive a group from it

**Also seen in.** playback.rs (a clip's cues and marker), mod.rs (the catalogue's
own timeline, one cue per scene)

**When you want this.** An animation is easier to direct as named stretches of
time - "intro", "travel", "spin", "outro" - each with its own easing, plus
markers for beats. Shapes then read "how far through travel are we" instead of
doing time arithmetic themselves.

**The shape.** `AnimationTimeline::new(duration, fps)` holds cues
(`add_cue(name, start, end, easing)`) and markers (`add_marker(name, time)`).
`timeline.progress(name, t)` gives a cue's eased progress (an `Option`);
a `TimelineCue` also answers `linear_progress`, its start, end and easing. The
timeline formats a timecode, gives the frame number and count, and lists the
cues and markers active at a time. Here the progress values drive a
`DrawingGroup` through a `DrawingTransform` and an opacity.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/timeline.rs
        let mut timeline = AnimationTimeline::new(8.0, 30.0).unwrap();
        let mut cues = Vec::new();
        for (name, start, end, easing) in [("intro", 0.0, 1.5, EasingKind::SmoothStep), ("travel", 1.0, 6.0, EasingKind::CubicInOut), ("spin", 2.0, 5.0, EasingKind::BackOut), ("outro", 6.5, 8.0, EasingKind::SineIn)] {
            cues.push(timeline.add_cue(name, start, end, easing).unwrap().clone());
        }
        let mut markers = Vec::new();
        for i in 1..=4 {
            markers.push(timeline.add_marker(&format!("beat {i}"), 1.5 + i as f64).unwrap().clone());
        }
```

Reading it each frame:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/timeline.rs
        let travel = self.timeline.progress("travel", seconds).unwrap_or(0.0);
        let spin = self.timeline.progress("spin", seconds).unwrap_or(0.0);
        let fade = self.timeline.progress("intro", seconds).unwrap_or(0.0) * (1.0 - self.timeline.progress("outro", seconds).unwrap_or(0.0));
        let readout = format!("{}   frame {} / {}   active: {}", self.timeline.format_timecode(seconds), self.timeline.frame_at(seconds), self.timeline.frame_count(), self.active_names(seconds));
        let markers: Vec<f64> = self.timeline.get_active_cues(seconds).iter().filter(|c| c.is_marker()).map(|c| c.start_time()).collect();
```

What the cues drive - a group with one transform and one opacity:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/timeline.rs
        // What the cues drive: a puck (a group) that travels, spins and fades in and out.
        let mut puck = DrawingGroup::new(Some(Color::from_rgb(255, 220, 140)));
        puck.add(fill_rect(-26.0, -26.0, 52.0, 52.0, None, 8.0));
        puck.add(disc(0.0, -14.0, 6.0, Some(BACKDROP)));
        let transform = DrawingTransform::new(PointF::new(Easing::lerp_f32(RULER_LEFT + 40.0, RULER_RIGHT - 40.0, travel), 600.0), DrawingTransformOptions { rotation: (spin * 360.0) as f32, ..DrawingTransformOptions::default() }).unwrap();
        now.add_shape(DrawingShape::from(puck).with_transform(transform).with_opacity(fade.clamp(0.0, 1.0) as f32));
```

A cue's linear and eased progress side by side; an overshooting easing passes 1:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/timeline.rs
            let linear = cue.linear_progress(seconds) as f32;
            let eased = cue.progress(seconds) as f32;
            if linear > 0.0 {
                now.add_shape(fill_rect(RULER_LEFT, y - 10.0, w * linear, 12.0, Some(CUE_COLORS[i]), 0.0));
            }
            // An overshooting curve (BackOut) passes 1; the bar stops at the end and the number shows the overshoot.
            if eased > 0.0 {
                now.add_shape(fill_rect(RULER_LEFT, y + 6.0, (w * eased.min(1.0)).max(1.0), 12.0, Some(CUE_COLORS[i]), 0.0));
            }
```

**Watch for.**
- A group's children are in the group's coordinates: the puck is drawn around
  (0, 0) and the transform puts it in place.
- A group's opacity below 1 draws the group whole and then fades it, so its
  children never show through each other.
- Markers are cues too: `get_active_cues` returns a marker in the frame it falls
  in, and `is_marker` tells them apart.
- Cues may overlap ("intro" and "travel" here); several can be active at once.

**See also.** "Script a PlaybackController and show a clip's timecode with a
DebugOverlay"; "Put a scene catalogue on one timeline and drive it from the
host's clock"; the AGENT-README section THE ANIMATION MODEL.

### Script a PlaybackController and show a clip's timecode with a DebugOverlay

**Also seen in.** page.rs (the catalogue's own PlaybackController seeked to the
host's clock, and an overlay-only session drawn over the whole canvas)

**When you want this.** A clip needs transport controls - play, pause, a speed
(backwards too), seeks, frame steps, looping - and a way to see where it is while
you work on it: the timecode, the frame number and the active cues printed over
the clip.

**The shape.** `PlaybackController::new(timeline)` is a pure state machine over a
timeline: calls change its state, `advance(elapsed)` moves its time (each step
capped at 0.1 s by default, so a stall does not jump the clip), and `time()` is
what the clip's session is set to. Because it reads no clock, the scene rebuilds
it every frame by replaying a script of calls at fixed 30-a-second ticks up to
the scene's time - so a seek in the page shows exactly what playing shows. The
clip session carries a `DebugOverlay` made from the same timeline.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/playback.rs
type Act = fn(&mut PlaybackController);
const SCRIPT: [(f64, &str, Option<Act>); 8] = [
    (0.0, "Play()", Some(|p| p.play())),
    (1.4, "Pause()", Some(|p| p.pause())),
    (2.0, "Speed = 2; Play()", Some(|p| {
        p.set_speed(2.0);
        p.play();
    })),
    (3.0, "SeekBy(-2)", Some(|p| p.seek_by(-2.0))),
    (3.8, "Speed = -1 (backwards)", Some(|p| {
        p.set_speed(-1.0);
    })),
    (4.8, "Step(3) - pauses", Some(|p| p.step(3))),
    (5.4, "IsLooping = true; Speed = 1.5; Play()", Some(|p| {
        p.set_is_looping(true);
        p.set_speed(1.5);
        p.play();
    })),
    (6.6, "a 0.5 s stall -> Advance(0.5): capped at 0.1 s", None),
];
```

The clip: a timeline with two cues and a marker, shapes that read it through
`AnimatedShape`s, and the overlay:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/playback.rs
        let mut timeline = AnimationTimeline::new(5.0, 30.0).unwrap();
        timeline.add_cue("rise", 0.0, 2.0, EasingKind::CubicOut).unwrap();
        timeline.add_cue("spin", 1.5, 4.0, EasingKind::SineInOut).unwrap();
        timeline.add_marker("flash", 2.5).unwrap();
        let shared = Rc::new(timeline.clone());
        let mut clip = create_session(CLIP_WIDTH as u32, CLIP_HEIGHT as u32, Color::from_rgb(24, 34, 60), fonts);
        clip.add_layer("Shapes", Color::from_rgb(255, 176, 72));
        let t1 = shared.clone();
        clip.draw_shape(AnimatedShape::new(
            move |t| {
                let y = Easing::lerp_f32(300.0, 180.0, t1.progress("rise", t).unwrap_or(0.0));
                let mut b = DrawingGroup::new(Some(Color::from_rgb(255, 176, 72)));
                b.add(fill_rect(-50.0, -50.0, 100.0, 100.0, None, 12.0));
                b.add(disc(0.0, -28.0, 10.0, Some(Color::from_rgb(24, 34, 60))));
                let transform = DrawingTransform::new(PointF::new(320.0, y), DrawingTransformOptions { rotation: (t1.progress("spin", t).unwrap_or(0.0) * 360.0) as f32, ..DrawingTransformOptions::default() }).unwrap();
                Some(DrawingShape::from(b).with_transform(transform))
            },
            0.0,
        ));
        let t2 = shared.clone();
        clip.draw_shape(AnimatedShape::new(move |t| if t2.frame_at(t) == t2.frame_at(2.5) { Some(ring(320.0, 180.0, 150.0, 6.0, Some(Color::from_rgb(255, 240, 200))).into()) } else { None }, 0.0));
        let mut overlay = DebugOverlay::new(Some(fonts.clone()), Some(timeline.clone()));
        overlay.show_cues = true;
        overlay.corner = DebugOverlayCorner::BottomLeft;
        clip.set_debug_overlay(Some(overlay));
```

Each frame: the controller replayed from the start, then the clip set to its
time and drawn into its box:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/playback.rs
        // Replay the script up to now, one 30 fps tick at a time: the controller is a pure state machine.
        let mut playback = PlaybackController::new(self.timeline.clone());
        let ticks = ((seconds / STEP) + 1e-9).floor() as i64;
        let mut next = 0;
        let mut current: Option<usize> = None;
        for k in 0..=ticks {
            let now = k as f64 * STEP;
            let mut elapsed = STEP;
            while next < SCRIPT.len() && SCRIPT[next].0 <= now + 1e-9 {
                match SCRIPT[next].2 {
                    None => elapsed = 0.5,
                    Some(act) => act(&mut playback),
                }
                current = Some(next);
                next += 1;
            }
            if k > 0 {
                playback.advance(elapsed);
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/playback.rs
        let lines = [
            format!("Time {:.3} s   Frame {}", playback.time(), playback.frame()),
            format!("IsPlaying {}   Speed {}   IsLooping {}   IsAtEnd {}", playback.is_playing(), playback.speed(), playback.is_looping(), playback.is_at_end()),
        ];
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/playback.rs
        self.clip.set_time(playback.time());
        let target = part(&self.frame, 48.0, 145.0, CLIP_WIDTH, CLIP_HEIGHT, width, height);
        self.clip.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(target), ..Default::default() });
```

**Watch for.**
- `step(frames)` pauses the controller; the script's label says so.
- The cap on one advance is the controller's `max_step` (0.1 s unless changed
  with `set_max_step`); a long stall advances the clip by at most that much.
- A clip whose shapes read the timeline from inside `AnimatedShape` closures
  needs its own copy of it: the sample shares one through an `Rc`.
- The overlay is drawn LAST over the session, in output pixels, and draws
  nothing when no font can be used.
- In an application that runs live, seek the controller to the frame's time (or
  advance it by the frame's delta) from the host's clock, as the page does; never
  read a clock of your own.

**See also.** "Lay out a timeline of eased cues and markers and drive a group
from it"; "Put a scene catalogue on one timeline and drive it from the host's
clock"; the AGENT-README sections THE DEBUG OVERLAY and THE RULE: NOTHING DRAWN
READS A CLOCK.

## Tracks, bindings and time windows

### Bind keyframe tracks to element properties and let set_time do the rest

**Also seen in.** transforms.rs, camera.rs, draw_on.rs, morph.rs (tracks bound to
transforms, the camera, trims and morph fractions); kit.rs (the `floats` and
`points` key-list helpers)

**When you want this.** Motion you can describe as keys - "be here at 2.5 s,
arriving with BackOut" - should not be hand-computed in a render loop. Bind a
track to a property once, and each frame is only `session.set_time(t)`.

**The shape.** `PointTrack`, `FloatTrack` and `ColorTrack` are keyframe tracks:
keys in time order, each with the easing of the segment ARRIVING at it, plus
hold keys and a loop mode (`Hold`, `Loop`, `PingPong`). Adding a shape to a
layer with `add_element` (or drawing it through the session) returns its
`ElementId`; `session.animations_mut().bind(id, AnimatedProperty::.., track)`
binds the track. The scene's `render` then sets the time and draws.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframes.rs
/// Four keys along the lane, each segment arriving with the lane's easing.
fn lane(i: usize, easing: EasingKind) -> PointTrack {
    let y = lane_y(i);
    points(&[(0.0, LANE_LEFT, y, L), (2.5, LANE_RIGHT, y, easing), (5.0, (LANE_LEFT + LANE_RIGHT) / 2.0, y, easing), (7.5, LANE_LEFT, y, easing)])
}
```

Hold keys, and tracks that loop or ping-pong:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframes.rs
        let mut hold = PointTrack::new();
        hold.add(0.0, PointF::new(LANE_LEFT, lane_y(5)), L).unwrap();
        for i in 1..=4 {
            hold.add_hold(i as f64 * 1.6, PointF::new(Easing::lerp_f32(LANE_LEFT, LANE_RIGHT, i as f64 / 4.0), lane_y(5))).unwrap();
        }
        lanes.push(("hold keys", hold));
        lanes.push(("loop", points(&[(0.0, LANE_LEFT, lane_y(6), L), (1.5, LANE_RIGHT, lane_y(6), EasingKind::QuadInOut)]).with_loop_mode(TrackLoopMode::Loop)));
        lanes.push(("ping-pong", points(&[(0.0, LANE_LEFT, lane_y(7), L), (1.5, LANE_RIGHT, lane_y(7), EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::PingPong)));
```

Each ball is drawn around (0, 0), added to get its id, and bound:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframes.rs
            let ball = session.get_layer_mut("Moving").unwrap().add_element(disc(0.0, 0.0, 11.0, Some(color)));
            session.animations_mut().bind(ball, AnimatedProperty::Position, track).unwrap();
```

A group whose anchor, rotation, scale and opacity are tracks, and a group whose
children take their colour from a colour track:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframes.rs
        let mut badge = DrawingGroup::new(Some(Color::from_rgb(255, 210, 120)));
        badge.add(polygon(&star(1040.0, 300.0, 70.0, 32.0), None));
        badge.add(disc(1040.0, 300.0, 18.0, Some(BACKDROP)));
        let badge = session.get_layer_mut("Moving").unwrap().add_element(badge);
        let mut a = session.animations_mut();
        a.bind(badge, AnimatedProperty::Anchor, points(&[(0.0, 1040.0, 300.0, L)])).unwrap();
        a.bind(badge, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (4.0, 360.0, EasingKind::CubicInOut), (8.0, 0.0, EasingKind::CubicInOut)])).unwrap();
        a.bind(badge, AnimatedProperty::Scale, floats(&[(0.0, 0.4, L), (2.0, 1.2, EasingKind::ElasticOut), (6.0, 1.2, L), (8.0, 0.4, EasingKind::BackIn)])).unwrap();
        a.bind(badge, AnimatedProperty::Opacity, floats(&[(0.0, 0.0, L), (0.8, 1.0, L), (7.2, 1.0, L), (8.0, 0.0, L)])).unwrap();
        // A group whose children take the colour track's colour.
        let mut swatches = DrawingGroup::new(None);
        for i in 0..4 {
            swatches.add(fill_rect(960.0 + (i as f32 * 42.0), 520.0, 34.0, 80.0, None, 5.0));
        }
        let swatches = session.get_layer_mut("Moving").unwrap().add_element(swatches);
        let colors = ColorTrack::from_keys(&[(0.0, Color::from_rgb(255, 90, 120), L), (2.5, Color::from_rgb(255, 200, 80), EasingKind::SineInOut), (5.0, Color::from_rgb(90, 200, 255), EasingKind::SineInOut), (8.0, Color::from_rgb(255, 90, 120), EasingKind::SineInOut)]).unwrap();
        session.animations_mut().bind(swatches, AnimatedProperty::Color, colors).unwrap();
```

The whole frame:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframes.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

The two key-list helpers the scenes share:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/kit.rs
/// A float track from (time, value, easing) keys.
pub fn floats(keys: &[(f64, f32, EasingKind)]) -> FloatTrack {
    FloatTrack::from_keys(keys).unwrap()
}

/// A point track from (time, x, y, easing) keys.
pub fn points(keys: &[(f64, f32, f32, EasingKind)]) -> PointTrack {
    let keys: Vec<(f64, PointF, EasingKind)> = keys.iter().map(|(t, x, y, e)| (*t, PointF::new(*x, *y), *e)).collect();
    PointTrack::from_keys(&keys).unwrap()
}
```

**Watch for.**
- Rotation and scale turn about the element's ANCHOR: bind `Anchor` to the
  shape's centre (a one-key track) or it turns about (0, 0).
- A colour track bound to a group sets its CONTENT colour: only children without
  a colour of their own (`None`) take it.
- A property the target does not have is refused when the binding is made, with
  a message saying what the target takes.
- Bindings apply in the order bound; a later binding of the same property wins.
- Keep the `ElementId`, not the shape: a clone of a shape keeps its id, and
  `session.find_element(id)` reaches it on any layer.

**See also.** "Bind transforms to elements and to a whole layer, and outline
the transformed bounds"; the AGENT-README section THE ANIMATION MODEL.

### Bind transforms to elements and to a whole layer, and outline the transformed bounds

**Also seen in.** keyframes.rs

**When you want this.** A bar turns about one end, a square breathes and rocks
about its centre, an arrow fades; a whole layer of satellites orbits and
breathes as one; and you need each moving element's real on-screen box (for a
selection outline, a hit area or a collision).

**The shape.** Elements drawn through the session (`draw_rectangle`,
`draw_arrow`, `draw_circle`, `draw_text`) return `ElementId`s and go on the
active layer. Element tracks bind with the id; layer tracks bind with
`BindingTarget::layer("Name")`. After `set_time`, `find_element(id)` and
`get_transformed_bounds()` give the box at this time, drawn here on a "Bounds"
layer cleared each frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transforms.rs
        frame.add_layer("Shapes", ACCENT);
        let bar = frame.draw_rectangle(200.0, 281.0, 110.0, 18.0, None, Some(Color::from_rgb(120, 170, 255)), true, 0.0).unwrap();
        let square = frame.draw_rectangle(170.0, 430.0, 80.0, 80.0, None, Some(Color::from_rgb(140, 230, 160)), true, 10.0).unwrap();
        let arrow = frame.draw_arrow(80.0, 660.0, 330.0, 620.0, Some(16.0), Some(Color::from_rgba(255, 120, 150, 255)), Some(60.0)).unwrap();
        let mut a = frame.animations_mut();
        a.bind(bar, AnimatedProperty::Anchor, points(&[(0.0, 200.0, 290.0, L)])).unwrap();
        a.bind(bar, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (4.0, 360.0, L)]).with_loop_mode(TrackLoopMode::Loop)).unwrap();
        a.bind(square, AnimatedProperty::Anchor, points(&[(0.0, 210.0, 470.0, L)])).unwrap();
        a.bind(square, AnimatedProperty::Scale, floats(&[(0.0, 0.5, L), (2.0, 1.4, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::PingPong)).unwrap();
        a.bind(square, AnimatedProperty::Rotation, floats(&[(0.0, -20.0, L), (2.0, 20.0, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::PingPong)).unwrap();
        a.bind(arrow, AnimatedProperty::Opacity, floats(&[(0.0, 1.0, L), (2.0, 0.25, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::PingPong)).unwrap();
        frame.add_layer("Orbit", Color::from_rgb(255, 210, 120));
        frame.draw_circle(1050.0, 410.0, 26.0, None, None, true).unwrap();
        for i in 0..6 {
            let angle = i as f64 * std::f64::consts::PI / 3.0;
            frame.draw_circle(1050.0 + (130.0 * angle.cos() as f32), 410.0 + (130.0 * angle.sin() as f32), 14.0, None, Some(Color::from_rgb(120 + (i * 20) as u8, 170, 255)), true).unwrap();
        }
        frame.draw_text("layer", 1050.0, 560.0, 18.0, TextShapeOptions { color: Some(INK), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap();
        let mut a = frame.animations_mut();
        a.bind(BindingTarget::layer("Orbit"), AnimatedProperty::Anchor, points(&[(0.0, 1050.0, 410.0, L)])).unwrap();
        a.bind(BindingTarget::layer("Orbit"), AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (8.0, 360.0, L)]).with_loop_mode(TrackLoopMode::Loop)).unwrap();
        a.bind(BindingTarget::layer("Orbit"), AnimatedProperty::Scale, floats(&[(0.0, 0.8, L), (2.0, 1.1, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::PingPong)).unwrap();
        frame.add_layer("Bounds", Color::from_rgba(236, 236, 244, 120));
```

Each frame, the bounds at this time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transforms.rs
        self.frame.set_time(seconds);
        let boxes: Vec<_> = self.outlined.iter().filter_map(|id| self.frame.find_element(*id).and_then(|e| e.get_transformed_bounds())).collect();
        let bounds = self.frame.get_layer_mut("Bounds").unwrap();
        bounds.clear();
        for b in boxes {
            bounds.add_shape(outline_rect(b.x, b.y, b.width, b.height, 1.5, None, 0.0));
        }
        self.frame.render_with_background(scene, width, height);
```

**Watch for.**
- Read the bounds AFTER `set_time`: the bindings are applied there.
- A shape with `None` colour takes its layer's colour (the circles of "Orbit").
- Rotation is in degrees, clockwise.
- To move an element along its OWN rotated axes, nest it in a group that carries
  the rotation and move the element inside the group.

**See also.** "Fade elements one by one or as one group"; "Bind keyframe tracks
to element properties and let set_time do the rest".

### Fade elements one by one or as one group

**Also seen in.** timeline.rs (a group faded by `with_opacity`)

**When you want this.** Two overlapping shapes fade together. Faded one by one,
their overlap shows through; put in a group and faded as a unit, they look like
one shape fading.

**The shape.** Both pairs sit in a session with a TRANSPARENT background drawn
over a checkerboard. Two discs are drawn separately; two more go into a
`DrawingGroup` drawn with `draw_shape`. One opacity track, cloned, is bound to
all three ids.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transforms.rs
        // The faded discs, in a session of their own drawn over transparency.
        let mut panel = create_session(PANEL_WIDTH as u32, PANEL_HEIGHT as u32, Color::TRANSPARENT, fonts);
        panel.add_layer("Discs", Color::from_rgb(255, 176, 72));
        let left = panel.draw_circle(130.0, 150.0, 80.0, None, None, true).unwrap();
        let right = panel.draw_circle(230.0, 150.0, 80.0, None, Some(Color::from_rgb(120, 170, 255)), true).unwrap();
        let mut pair = DrawingGroup::new(None);
        pair.add(disc(130.0, 380.0, 80.0, None));
        pair.add(disc(230.0, 380.0, 80.0, Some(Color::from_rgb(120, 170, 255))));
        let pair = panel.draw_shape(pair);
        let fade = floats(&[(0.0, 1.0, L), (2.0, 0.35, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::PingPong);
        for id in [left, right, pair] {
            panel.animations_mut().bind(id, AnimatedProperty::Opacity, fade.clone()).unwrap();
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transforms.rs
        self.panel.set_time(seconds);
        let target = part(&self.frame, PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, width, height);
        self.panel.render_with(scene, width, height, &SessionRenderOptions { include_background: false, target: Some(target), ..Default::default() });
```

**Watch for.**
- An element's opacity multiplies its own paint; a group's opacity below 1 draws
  the group whole first and then fades it - its children never show through
  each other.
- The checkerboard is drawn on the FRAME session under the panel's box; the panel
  itself is drawn without its background so the transparency shows.

**See also.** "Fade a whole composition, or one layer, and draw it with or
without its background"; the AGENT-README section GRADIENTS AND FADES (FADES).

### Add elements once with time windows and let the time decide what exists

**Also seen in.** morph.rs (each morph step in its own window), layout.rs and
playback.rs (AnimatedShape)

**When you want this.** A drawing builds up over time - hundreds of threads
appearing one after another, some flashing briefly - and the viewer can seek
back and forth. Rather than adding and removing shapes as the time moves, add
everything once with the time it exists; seeking back then needs no rebuilding.
For the few things that change continuously (a pen, a read-out), an
`AnimatedShape` rebuilds its shape from the time.

**The shape.** `DrawingShape::from(shape).with_time_window(Some(start), end)`
gives an element a start and an optional end; `set_time` decides which exist.
`AnimatedShape::new(|t| Option<DrawingShape>, 0.0)` is an element made for each
moment by a function of the time (`None` draws nothing); it may capture data
moved into the closure.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/time_keys.rs
        let threads = session.add_layer("Threads", INK);
        let ramp = ColorRamp::from_colors(&[Color::from_rgb(246, 112, 168), Color::from_rgb(232, 146, 92), Color::from_rgb(156, 122, 248)]).unwrap();
        let mut windows = Vec::with_capacity(THREAD_COUNT);
        for k in 0..THREAD_COUNT {
            let appear = k as f64 * DRAW_SECONDS / THREAD_COUNT as f64;
            let (a, b) = ends(appear);
            let flash = k % 7 == 3;
            let end = if flash { Some(appear + 1.2) } else { None };
            let color = ramp.at_with_alpha(k as f64 / THREAD_COUNT as f64, if flash { 255 } else { 90 });
            threads.add_shape(DrawingShape::from(line(a.x, a.y, b.x, b.y, if flash { 3.0 } else { 1.2 }, Some(color))).with_time_window(Some(appear), end));
            windows.push((appear, end));
        }
        let now = session.add_layer("Now", ACCENT);
        now.add_shape(AnimatedShape::new(
            |t| {
                if t > DRAW_SECONDS {
                    return None;
                }
                let (a, b) = ends(t);
                let mut pen = DrawingGroup::new(Some(ACCENT));
                pen.add(line(a.x, a.y, b.x, b.y, 3.0, None));
                pen.add(disc(a.x, a.y, 7.0, None));
                pen.add(disc(b.x, b.y, 7.0, None));
                Some(pen.into())
            },
            0.0,
        ));
        let fonts = fonts.clone();
        now.add_shape(AnimatedShape::new(
            move |t| {
                let visible = windows.iter().filter(|(s, e)| t >= *s && e.map_or(true, |e| t < e)).count();
                let text = format!("{THREAD_COUNT} threads on the layer, {visible} existing at {t:.2} s");
                TextShape::new(&text, 32.0, 690.0, 16.0, &fonts, TextShapeOptions { color: Some(INK), ..TextShapeOptions::default() }).ok().map(DrawingShape::from)
            },
            0.0,
        ));
```

The frame is then only:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/time_keys.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.**
- The read-out counts an element as existing from `t >= start` to `t < end`;
  an end of `None` means it stays.
- The positions of every thread come from the same pure function of time
  (`ends`) that the pen uses, so the pen always sits on the thread being drawn.
- An `AnimatedShape` closure that makes text should not panic when making the
  text fails: the read-out uses `.ok()` and draws nothing instead.

**See also.** "Morph between shapes and between glyph outlines" in
BLUEPRINTS-Animation-FillsPathsAndEffects.md; the AGENT-README section THE
ANIMATION MODEL (TIME WINDOWS).

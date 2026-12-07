# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: SVG documents and Lottie animations

These recipes bring authored artwork into a drawing session. An SVG document
is drawn as an element whose parts are reached by their ids and animated
with tracks - gears turning about their own centres, clock hands, tick marks
drawing on - or played with its own SMIL or CSS animation at the session's
time, so it pauses and seeks with everything else; its report lists exactly
what was not drawn or not played. An `AnimatedShape` adds an element made
afresh for each moment, here a highlight that moves over the document's
parts.

A Lottie animation is a session element too: it loops, bounces or plays at
another speed on the host's clock, plays one named marker's span, puts its
markers on the clock as named points, and is handed the pictures its image
layers name, since the crate never fetches an image itself. Reach for this
file when a designer's SVG or Lottie file should move in step with the rest
of an animation.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw an SVG document as an element and animate its parts by id](#draw-an-svg-document-as-an-element-and-animate-its-parts-by-id)
- [Play an SVG document's own SMIL or CSS animation at the session's time](#play-an-svg-documents-own-smil-or-css-animation-at-the-sessions-time)
- [List what an SVG document does not draw or play](#list-what-an-svg-document-does-not-draw-or-play)
- [Draw an element made afresh for each moment with AnimatedShape](#draw-an-element-made-afresh-for-each-moment-with-animatedshape)
- [Play a Lottie animation as a session element: loop, ping-pong or a speed](#play-a-lottie-animation-as-a-session-element-loop-ping-pong-or-a-speed)
- [Play one Lottie marker's span and put the markers on the host's clock](#play-one-lottie-markers-span-and-put-the-markers-on-the-hosts-clock)
- [Feed a Lottie image layer the pictures it names](#feed-a-lottie-image-layer-the-pictures-it-names)

## Related blueprints

- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - serving the SVG, Lottie and picture files from the backend and reading them once
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - the picture-pixels form and PNG pictures a Lottie image layer is fed
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - tracks, bindings and named points on the clock
- [BLUEPRINTS-Animation-WipesBlendsAndLooks.md](BLUEPRINTS-Animation-WipesBlendsAndLooks.md) - fixed-width strokes, which SVG reaches through `vector-effect`
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## SVG documents

### Draw an SVG document as an element and animate its parts by id

**Also seen in.** AGENT-README.txt "SVG DOCUMENTS: PARTS, AND THE DOCUMENT'S OWN ANIMATION"

**When you want this.** Artwork drawn in an SVG editor - a gear train, a clock
face - should move piece by piece: gears turning about their own centres at
their ratios, clock hands turning, tick marks drawing on, an arrow fading in.
The document is not edited; the program animates its parts by their element
ids.

**The shape.** `DrawingSvgShape::new(svg, destination, DrawingSvgAspect::Meet)`
fits the document into a rectangle of the drawing. `get_part_mut(id)` reaches
an element by id (here to set its `pivot`, in document coordinates), and
`bind_part(id, property, FloatTrack)` binds a property of that part -
`Rotation`, `Opacity`, `TrimEnd` - to a track evaluated at the session's time.
`session.draw_svg_shape` adds it and returns an element id, which can be bound
like any other element (opacity, position, scale) through
`session.animations_mut()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_parts.rs
fn bind_gear(train: &mut DrawingSvgShape, id: &str, centre: PointF, degrees_per_second: f32) {
    train.get_part_mut(id).unwrap().pivot = Some(centre);
    train.bind_part(id, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (8.0, degrees_per_second * 8.0, L)])).unwrap();
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_parts.rs
        let gears = load_svg("gear-train").expect("the gear train loads");
        let mut train = DrawingSvgShape::new(gears, RectangleF::new(40.0, 140.0, 720.0, 520.0), DrawingSvgAspect::Meet);
        bind_gear(&mut train, "gear1", PointF::new(180.0, 200.0), 45.0);
        bind_gear(&mut train, "gear2", PointF::new(340.0, 200.0), -45.0 * 100.0 / 60.0);
        bind_gear(&mut train, "gear3", PointF::new(410.71, 270.71), 45.0 * 100.0 / 40.0);
        train.bind_part("arrow", AnimatedProperty::Opacity, floats(&[(1.0, 0.0, L), (2.0, 1.0, L)])).unwrap();
        train.bind_part("arrow", AnimatedProperty::TrimEnd, floats(&[(1.0, 0.0, L), (2.5, 1.0, EasingKind::SineInOut)])).unwrap();
        let train = session.draw_svg_shape(train);
        session.animations_mut().bind(train, AnimatedProperty::Opacity, floats(&[(0.0, 0.0, L), (0.8, 1.0, EasingKind::CubicOut)])).unwrap();

        let clock = load_svg("clock").expect("the clock loads");
        let mut face = DrawingSvgShape::new(clock, RectangleF::new(840.0, 170.0, 380.0, 380.0), DrawingSvgAspect::Meet);
        let pivot = PointF::new(150.0, 150.0);
        for hand in ["hour", "minute", "second"] {
            face.get_part_mut(hand).unwrap().pivot = Some(pivot);
        }
        face.bind_part("second", AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (8.0, 720.0, L)])).unwrap();
        face.bind_part("minute", AnimatedProperty::Rotation, floats(&[(0.0, 60.0, L), (8.0, 120.0, L)])).unwrap();
        face.bind_part("hour", AnimatedProperty::Rotation, floats(&[(0.0, 300.0, L), (8.0, 305.0, L)])).unwrap();
        face.bind_part("ticks", AnimatedProperty::TrimEnd, floats(&[(0.8, 0.0, L), (2.6, 1.0, EasingKind::SineInOut)])).unwrap();
        let face = session.draw_svg_shape(face);
        let mut a = session.animations_mut();
        a.bind(face, AnimatedProperty::Anchor, points(&[(0.0, 1030.0, 360.0, L)])).unwrap();
        a.bind(face, AnimatedProperty::Position, points(&[(0.0, 420.0, 0.0, L), (1.4, 0.0, 0.0, EasingKind::CubicOut)])).unwrap();
        a.bind(face, AnimatedProperty::Scale, floats(&[(0.0, 0.5, L), (1.6, 1.0, EasingKind::BackOut)])).unwrap();
```

The scene's `render` is then nothing but the session at the time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_parts.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.**
- Pivots and part overrides are in DOCUMENT coordinates (after the viewBox),
  not the drawing's; the default pivot is the centre of each part's box.
- `TrimEnd` cuts strokes only, each path by the same fraction - a "draw on"
  for line art.
- An id inside content that a `<use>` instances does not reach the scene, so it
  cannot be a part: give each `<use>` element its own id and animate that.
- Scaling the whole element about a point needs its `Anchor` bound first (here
  a one-key point track at the clock's centre in drawing units).
- `kit::floats` and `kit::points` are the sample's short constructors for
  `FloatTrack::from_keys` and `PointTrack::from_keys`.

### Play an SVG document's own SMIL or CSS animation at the session's time

**Also seen in.** svg_css.rs (the same scene shape for CSS `@keyframes`)

**When you want this.** The SVG already animates itself - written with SMIL
`<animate>`, `<animateTransform>`, `<animateMotion>`, or with CSS `@keyframes`
in its `<style>` - and the application just wants it played, in step with
everything else, under its own clock (so pausing and seeking work).

**The shape.** Nothing beyond drawing it: `session.draw_svg(&svg, destination,
aspect)` adds the document as an element, and the document's own animations
are evaluated at the session's time every frame. Setting the session's time
from the frame is all the playing there is.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_smil.rs
impl SvgSmilScene {
    pub fn new(fonts: &FontRegistry) -> SvgSmilScene {
        let mut session = create_frame_session(fonts, TITLE, DESCRIPTION);
        let svg = load_svg("smil-scene").expect("the SMIL document loads");
        let notes = session.add_layer("Notes", DIM);
        notes_and_report(notes, fonts, &svg, &["car: animateMotion along the road (mpath, rotate=auto)", "lights: set with syncbase begins (red -> amber -> green -> red)", "windmill: animateTransform rotate; fill at keyTimes (discrete)", "ball: translate with keySplines (calcMode spline)", "swatches: the group's fill animates; the white square", "   sets its own fill and keeps it", "ring: opacity and scale from values; line: dashoffset, frozen"], 830.0, 140.0, 64);
        session.add_layer("Art", INK);
        session.draw_svg(&svg, RectangleF::new(32.0, 120.0, 780.0, 520.0), DrawingSvgAspect::Meet);
        SvgSmilScene { session }
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_smil.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.**
- Only time-based timing plays: event begins (`click`, `mouseover`, any
  `id.event`) are ignored and reported. The sample's SMIL document has a click
  begin on purpose, to show it in the report.
- An animated property on a group reaches the elements inside it that do not
  set that property themselves; an element that sets its own keeps it, as in a
  browser.
- In CSS, other at-rules (`@media`, `@supports` ...) are ignored with
  everything inside them, and reported; transitions are ignored silently.
- A shape built with `DrawingSvgShape` can switch the document's own
  animation off (`play_document_animations`) or offset it
  (`document_time_offset`).

**See also.** "List what an SVG document does not draw or play".

### List what an SVG document does not draw or play

**Also seen in.** svg_smil.rs, svg_css.rs, svg_features.rs

**When you want this.** SVG files come from designers or tools and may use
features the crate approximates or leaves out (pattern paints, most filters,
event-driven animation, `@media`). The application should be able to see -
and here, show - exactly what was not drawn or not played, rather than guess
from the picture.

**The shape.** `DrawingSvg::report()` returns one "Kind: message" line per
thing not drawn, approximated or not played. The sample draws the lines beside
the document on a notes layer, wrapping them at a word boundary by hand.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_files.rs
/// The notes and the document's report beside a document drawn at the left of the frame: the
/// lines of `notes` (what to look at), then every line of `svg.report()` (what is not drawn or
/// not played), wrapped by hand at about `chars` characters.
pub fn notes_and_report(layer: &mut codebrix_webgpu_animation::models::DrawingLayer, fonts: &codebrix_webgpu_animation::text::FontRegistry, svg: &DrawingSvg, notes: &[&str], x: f32, mut y: f32, chars: usize) {
    use codebrix_webgpu_animation::text::TextAlign;
    use crate::demo::{label, ACCENT, DIM, INK};
    for n in notes {
        label(layer, fonts, n, x, y, 14.0, INK, TextAlign::Left);
        y += 22.0;
    }
    y += 12.0;
    let report = svg.report();
    label(layer, fonts, if report.is_empty() { "report(): empty - everything is drawn and played" } else { "report():" }, x, y, 14.0, ACCENT, TextAlign::Left);
    y += 22.0;
    for line in report {
        let mut rest = line.as_str();
        while !rest.is_empty() {
            let cut = if rest.chars().count() <= chars { rest.len() } else { rest.char_indices().take(chars).filter(|(_, c)| *c == ' ').map(|(i, _)| i).last().unwrap_or(rest.len()) };
            label(layer, fonts, rest[..cut].trim(), x, y, 12.0, DIM, TextAlign::Left);
            y += 17.0;
            rest = rest[cut..].trim_start();
        }
        y += 4.0;
    }
}
```

**Watch for.** Instead of reading `report()` yourself, a session can collect
the warnings of every SVG and Lottie document it draws:
`session.set_reports_document_warnings(true)`, then `session.take_reports()`
(each reported once, the first time the document is drawn).

### Draw an element made afresh for each moment with AnimatedShape

**Also seen in.** AGENT-README.txt "THE ANIMATION MODEL"

**When you want this.** Part of a drawing is easiest to say as a function of
time - a highlight frame that jumps from cell to cell every two seconds and
breathes, with the cell's name - rather than as tracks bound to properties.

**The shape.** `AnimatedShape::new(|t| Some(shape), initial_time)` wraps a
factory the session calls with its time; the factory builds a `DrawingGroup`
of ordinary shapes and returns it (`Some(g.into())`), or `None` to draw
nothing. `session.draw_shape` adds it to the active layer like any element.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_features.rs
        // The frame that moves from cell to cell (2 s each), with the cell's name.
        let fonts_for_frame = fonts.clone();
        let content = RectangleF::new(40.0, 100.0, 1200.0, 540.0 * 0.82);
        let scale = (content.width / 1200.0).min(content.height / 540.0);
        let left = content.x + (content.width - 1200.0 * scale) / 2.0;
        session.draw_shape(AnimatedShape::new(
            move |t| {
                let i = ((t / 2.0).floor().max(0.0) as usize) % CELLS.len();
                let (x, y, w, h, name) = CELLS[i];
                let mut g = DrawingGroup::new(None);
                // The frame and a faint wash over the cell breathe (their alpha follows the time), so the
                // scene is never still.
                let alpha = (170.0 + 85.0 * (t * 3.0).sin()) as u8;
                let frame = Color::from_rgba(ACCENT.r, ACCENT.g, ACCENT.b, alpha);
                g.add(fill_rect(left + (x - 8.0) * scale, content.y + (y - 8.0) * scale, (w + 16.0) * scale, (h + 16.0) * scale, Some(Color::from_rgba(ACCENT.r, ACCENT.g, ACCENT.b, alpha / 6)), 8.0));
                g.add(outline_rect(left + (x - 8.0) * scale, content.y + (y - 8.0) * scale, (w + 16.0) * scale, (h + 16.0) * scale, 2.0, Some(frame), 8.0));
                g.add(TextShape::new(name, left + (x - 8.0) * scale, content.y + (y - 14.0) * scale, 13.0, &fonts_for_frame, TextShapeOptions { color: Some(ACCENT), ..TextShapeOptions::default() }).ok()?);
                Some(g.into())
            },
            0.0,
        ));
```

**Watch for.**
- The factory owns what it needs (`move` with a cloned `FontRegistry`, which is
  a shared handle - the clone is the same registry).
- To place something over a part of an SVG drawn with `Meet`, work out the
  fitted scale and offset of the document box inside the destination yourself,
  as the sample does, or - when the document is drawn as a `DrawingSvgShape` -
  use that shape's `map_to_calibrated`.
- A shape whose geometry changes every frame is re-flattened every frame;
  keep factories for the parts that really change.

**See also.** "Rebuild a shape every frame with AnimatedShape" in
BLUEPRINTS-Animation-PicturesAndSprites.md.

## Lottie animations

### Play a Lottie animation as a session element: loop, ping-pong or a speed

**Also seen in.** lottie_features.rs, lottie_images.rs (both place through the same helper)

**When you want this.** A Lottie animation should play inside a drawing, in
step with everything else on the host's clock - looping, bouncing back and
forth, or at another speed - with a read-out of the frame it is on.

**The shape.** `session.draw_lottie(lottie, destination, aspect, options)` puts
a `DrawingLottieShape` on the active layer and returns its element id.
`LottiePlayOptions` say how it plays: `playback` (`Loop` by default,
`PingPong`, `Hold`), `speed`, `range`, `begin_time`, `start_offset`. Playback
is a function of the session time, so `set_time` and `render` are all a frame
does. The helper `place` also draws a box behind the animation, a caption, a
summary of the document, and an `AnimatedShape` that shows
`shape.frame_at(t)` live.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_files.rs
impl LottieFilesScene {
    pub fn new(fonts: &FontRegistry) -> LottieFilesScene {
        let mut session = create_frame_session(fonts, TITLE, DESCRIPTION);
        session.add_layer("Frames", DIM);
        session.add_layer("Lottie", INK);
        session.add_layer("Notes", DIM);
        let loop_ = LottiePlayOptions::default();
        let ping_pong = LottiePlayOptions { playback: LottiePlayback::PingPong, ..LottiePlayOptions::default() };
        let faster = LottiePlayOptions { speed: 1.5, ..LottiePlayOptions::default() };
        place(&mut session, fonts, "A_many_shapes.json", RectangleF::new(32.0, 130.0, 392.0, 392.0), loop_, "\"many shapes\" - loop");
        place(&mut session, fonts, "B_painterly.json", RectangleF::new(444.0, 130.0, 392.0, 392.0), ping_pong, "\"painterly\" - ping-pong");
        place(&mut session, fonts, "C_busy_scene.json", RectangleF::new(856.0, 130.0, 392.0, 392.0), faster, "\"busy scene\" - 1.5x speed");
```

The helper that places a document, keeps a clone of its shape and reads the
document's size, frame rate, duration and draw count:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_files.rs
/// [`place`], with the pictures of the document's image assets handed over (asset id, picture).
#[allow(clippy::too_many_arguments)]
pub(crate) fn place_with_images(session: &mut DrawingSession, fonts: &FontRegistry, name: &str, destination: RectangleF, options: LottiePlayOptions, caption: &str, images: &[(&str, ImageSource)]) -> Option<DrawingLottieShape> {
    let lottie = backend_lottie(name)?;
    let d = destination;
    session.get_layer_mut("Frames").unwrap().add_shape(fill_rect(d.x, d.y, d.width, d.height, Some(codebrix_webgpu_animation::Color::from_rgb(28, 31, 44)), 10.0));
    session.get_layer_mut("Frames").unwrap().add_shape(outline_rect(d.x, d.y, d.width, d.height, 1.0, Some(codebrix_webgpu_animation::Color::from_rgba(132, 138, 164, 90)), 10.0));
    session.set_active_layer("Lottie");
    let id = session.draw_lottie(lottie.clone(), destination, DrawingLottieAspect::Meet, options).ok()?;
    for (asset_id, picture) in images {
        session.find_element_mut(id)?.as_lottie_mut()?.set_image(asset_id, picture.clone());
    }
    let shape = session.find_element(id)?.as_lottie()?.clone();
    let notes = session.get_layer_mut("Notes").unwrap();
    label(notes, fonts, caption, d.x + d.width / 2.0, d.bottom() + 26.0, 15.0, INK, TextAlign::Center);
    let summary = format!("{} x {} at {} fps, {:.1} s, {} draws at frame 0", lottie.width(), lottie.height(), lottie.frame_rate(), lottie.duration(), lottie.draw_list(lottie.in_point(), kurbo_identity(), 1.0, true).draw_count());
    label(notes, fonts, &summary, d.x + d.width / 2.0, d.bottom() + 46.0, 13.0, DIM, TextAlign::Center);
    let readout = shape.clone();
    let fonts = fonts.clone();
    let (x, y) = (d.x + d.width / 2.0, d.bottom() + 66.0);
    session.get_layer_mut("Notes").unwrap().add_shape(AnimatedShape::new(
        move |t| Some(TextShape::new(&format!("frame {:.1}", readout.frame_at(t)), x, y, 13.0, &fonts, TextShapeOptions { color: Some(ACCENT), align: TextAlign::Center, ..TextShapeOptions::default() }).ok()?.into()),
        0.0,
    ));
    Some(shape)
}
```

**Watch for.**
- `draw_lottie` draws on the ACTIVE layer: the helper switches to the "Lottie"
  layer with `set_active_layer` before calling it, so the boxes go below and
  the notes above.
- Pause, speed and seek for the whole page are the host clock's. To restart or
  seek ONE animation, give it new options from the session time you are at
  (`set_play_options` with a new `begin_time` and `start_offset`).
- The element takes every element property - opacity, transform, time window,
  effects, bindings - like any other shape.
- Each frame evaluates the document again; an animated path is re-flattened
  every frame.

**See also.** "Read Lottie files served by the backend once and keep them by
name" in BLUEPRINTS-ModelAndAssetDelivery.md; "Play one Lottie marker's span and put the markers on the host's clock".

### Play one Lottie marker's span and put the markers on the host's clock

**Also seen in.** page.rs (defines each scene's `time_points` on the clock as "<scene>/<name>" and shows a button per point)

**When you want this.** The animation file carries named markers ("build",
"wave", "settle"). The application wants to play just one marker's span, to
light up which marker the playhead is in, and to let the rest of the page
jump to or react to a marker by name.

**The shape.** `LottieRange::Marker("wave")` in the play options plays one
marker's span. `lottie.markers()` lists the markers (name, frame, end frame) for
a read-out drawn by an `AnimatedShape` from `shape.frame_at(t)`. The shape's
`marker_times()` gives the session time at which each marker is first reached;
the scene returns them from `time_points`, and the page defines them on the
host's clock.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_features.rs
        let whole = place(&mut session, fonts, FILE, RectangleF::new(40.0, 120.0, 560.0, 420.0), LottiePlayOptions::default(), "the whole file, looping");
        let wave = LottiePlayOptions { range: LottieRange::Marker("wave".to_string()), playback: LottiePlayback::PingPong, ..LottiePlayOptions::default() };
        place(&mut session, fonts, FILE, RectangleF::new(720.0, 120.0, 480.0, 360.0), wave, "LottieRange::Marker(\"wave\"), ping-pong");
        // The marker row: each marker's name, lit while the playhead of the whole file is in it.
        if let (Some(shape), Some(lottie)) = (whole.clone(), backend_lottie(FILE)) {
            let markers = lottie.markers().to_vec();
            let fonts_row = fonts.clone();
            session.get_layer_mut("Notes").unwrap().add_shape(AnimatedShape::new(
                move |t| {
                    let frame = shape.frame_at(t);
                    let mut group = DrawingGroup::new(None);
                    for (i, m) in markers.iter().enumerate() {
                        let x = 70.0 + i as f32 * 180.0;
                        let inside = frame >= m.frame && frame < m.end_frame();
                        let (back, ink) = if inside { (ACCENT, codebrix_webgpu_animation::Color::from_rgb(18, 20, 30)) } else { (codebrix_webgpu_animation::Color::from_rgb(40, 44, 60), INK) };
                        group.add(fill_rect(x, 618.0, 160.0, 30.0, Some(back), 15.0));
                        group.add(TextShape::new(&format!("{} ({}-{})", m.name, m.frame, m.end_frame()), x + 80.0, 638.0, 14.0, &fonts_row, TextShapeOptions { color: Some(ink), align: TextAlign::Center, ..TextShapeOptions::default() }).ok()?);
                    }
                    Some(group.into())
                },
                0.0,
            ));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_features.rs
    fn time_points(&self) -> Vec<(String, f64)> {
        self.whole.as_ref().map(|s| s.marker_times()).unwrap_or_default()
    }
```

The page turns each scene's points into named points on the clock, offset by
the scene's start in the catalogue, and into markers on the catalogue's
timeline:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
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
```

**Watch for.**
- A marker without a duration plays to the end of the document.
- `marker_times()` counts from the shape's `begin_time`, playing forwards; a
  page that hosts the animation at an offset (here, the scene's start in the
  catalogue) adds that offset when it defines the points.
- Once defined, `frame.points.reached(..)`, `since(..)` and `crossed(..)` work
  for the marker names as for any named point on the clock.

### Feed a Lottie image layer the pictures it names

**Also seen in.** AGENT-README.txt "LOTTIE ANIMATIONS" (IMAGE LAYERS); pictures.rs (where the PNG picture is kept)

**When you want this.** A Lottie file has image layers (logos, photos, a
badge). The crate never fetches or decodes an image asset itself: the
application supplies a picture for each asset id - decoded pixels from the
backend, or a PNG or JPEG file's bytes read in the browser.

**The shape.** After `draw_lottie`, the scene reaches the element with
`session.find_element_mut(id)?.as_lottie_mut()?` and calls
`set_image(asset_id, picture)` with an `ImageSource`. The badge the backend
makes in code arrives in the picture-pixels form at start-up and is kept in a
thread-local by `set_backend_badge`; the same file is also fed a PNG decoded in
the browser, and placed once with no picture to show the report.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_images.rs
thread_local! {
    static BACKEND_BADGE: RefCell<Option<ImageSource>> = const { RefCell::new(None) };
}

/// Keeps the badge the backend made in code (its picture-pixels form, already read).
pub fn set_backend_badge(picture: ImageSource) {
    BACKEND_BADGE.with(|p| *p.borrow_mut() = Some(picture));
}

/// The badge the backend made (a 1 x 1 grey pixel when none was set).
fn backend_badge() -> ImageSource {
    BACKEND_BADGE.with(|p| p.borrow().clone()).unwrap_or_else(|| ImageSource::from_rgba(&[128, 128, 128, 255], 1, 1).unwrap())
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_images.rs
        let looping = LottiePlayOptions::default();
        place_with_images(&mut session, fonts, FILE, RectangleF::new(32.0, 150.0, 392.0, 294.0), looping.clone(), "pixels from the backend (PicturePixelsWriter)", &[(ASSET, backend_badge())]);
        place_with_images(&mut session, fonts, FILE, RectangleF::new(444.0, 150.0, 392.0, 294.0), looping.clone(), "a PNG file decoded in the browser", &[(ASSET, backend_png_picture())]);
        place(&mut session, fonts, FILE, RectangleF::new(856.0, 150.0, 392.0, 294.0), looping, "no picture handed over");
        let report = backend_lottie(FILE).map(|l| l.report()).unwrap_or_default();
        let line = if report.is_empty() { "report(): nothing".to_string() } else { format!("report(): {}", report.join("; ")) };
```

The call that hands each picture over is in the placing helper:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_files.rs
    let id = session.draw_lottie(lottie.clone(), destination, DrawingLottieAspect::Meet, options).ok()?;
    for (asset_id, picture) in images {
        session.find_element_mut(id)?.as_lottie_mut()?.set_image(asset_id, picture.clone());
    }
```

And the start-up loader reads the backend's badge from the picture-pixels form:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    // The picture of that file's image layer: a badge the backend made in code (pixels).
    let badge = pictures::lottie_badge_bytes().await.map_err(|e| format!("The Lottie badge could not be read from the backend: {}", e.message()))?;
    set_backend_badge(from_pixel_form(&badge)?);
```

**Watch for.**
- `lottie.images()` lists each asset the document names (id, authored size,
  location) - the list to fill.
- Pictures are placed as the document places them: fitted and centred into the
  asset's authored box, whatever the picture's own size.
- An image layer with no picture draws nothing and is reported as
  `ImageNeedsPixels`; `lottie.report()` is where to look when a layer is
  missing.
- A fallback picture (here a single grey pixel from
  `ImageSource::from_rgba`) keeps the scene drawable even when start-up did not
  set one.

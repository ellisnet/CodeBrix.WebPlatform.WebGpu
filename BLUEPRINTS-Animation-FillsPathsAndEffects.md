# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: fills, paths and effects

These recipes cover what the Animation crate paints beyond flat shapes: colour
ramps and the gradient fills that match them, linear and radial gradients on
shapes and text, paths written on with trims and dash offsets, elements sent
along a path with the tangent read back, morphs between shapes and between
glyph outlines, and paths combined, outlined and inflated as areas. They go
on to the GPU passes - shadows, glows and blurs on one element or a whole
layer with every parameter bound to a track, a shadow that keeps its
direction while the element turns, bloom, vignette and tone curve on a
layer, and transitions between two layers - and end with noise drawn on the
GPU, seeded randomness and exact noise on the CPU, particle systems that are
pure functions of the time, and motion blur averaged from sub-frames through
the `VectorScene`.

Reach for this file when a scene needs more than solid colours and still
outlines, or when you must choose between work done per pixel on the page's
one CPU thread and the same look done as a GPU pass. Every technique here
keeps the rule that nothing drawn reads a clock, so a seek shows exactly what
playing shows.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Sample a colour ramp and build a gradient fill that matches it](#sample-a-colour-ramp-and-build-a-gradient-fill-that-matches-it)
- [Paint shapes and text with linear and radial gradient fills](#paint-shapes-and-text-with-linear-and-radial-gradient-fills)
- [Draw a path on with TrimEnd and send a marker along it on the same track](#draw-a-path-on-with-trimend-and-send-a-marker-along-it-on-the-same-track)
- [Make a loading ring, a running piece and marching ants from trims and dash offsets](#make-a-loading-ring-a-running-piece-and-marching-ants-from-trims-and-dash-offsets)
- [Move elements along a path and read the tangent back](#move-elements-along-a-path-and-read-the-tangent-back)
- [Morph between shapes and between glyph outlines](#morph-between-shapes-and-between-glyph-outlines)
- [Combine paths as areas: union, intersect, subtract, exclusive or](#combine-paths-as-areas-union-intersect-subtract-exclusive-or)
- [Turn a stroke into a fillable outline while it draws on](#turn-a-stroke-into-a-fillable-outline-while-it-draws-on)
- [Inflate and deflate a shape](#inflate-and-deflate-a-shape)
- [Give an element a shadow, a glow or a blur and animate it](#give-an-element-a-shadow-a-glow-or-a-blur-and-animate-it)
- [Put one shadow under a whole layer and bind it by layer name](#put-one-shadow-under-a-whole-layer-and-bind-it-by-layer-name)
- [Keep a shadow's direction fixed while the element turns](#keep-a-shadows-direction-fixed-while-the-element-turns)
- [Put bloom, vignette and tone curve on a layer as GPU passes, and animate a blur](#put-bloom-vignette-and-tone-curve-on-a-layer-as-gpu-passes-and-animate-a-blur)
- [Transition between two layers on the GPU: dissolve, wipe, slide, push, fade through a colour](#transition-between-two-layers-on-the-gpu-dissolve-wipe-slide-push-fade-through-a-colour)
- [Draw evolving noise on the GPU with NoiseShape](#draw-evolving-noise-on-the-gpu-with-noiseshape)
- [Place things with a seeded DrawingRandom and fill exact noise on the CPU](#place-things-with-a-seeded-drawingrandom-and-fill-exact-noise-on-the-cpu)
- [Draw particle systems as pure functions of the time](#draw-particle-systems-as-pure-functions-of-the-time)
- [Average sub-frames for motion blur on the GPU through the VectorScene](#average-sub-frames-for-motion-blur-on-the-gpu-through-the-vectorscene)

## Related blueprints

- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the sessions, tracks and time windows these recipes bind to
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - masks and cameras, which effects follow and scale with
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - pictures computed per pixel and stretched by the GPU, beside the GPU passes here
- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - text outlines and gradient-filled letters
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - pipelines and WGSL when a look needs a shader of your own
- [BLUEPRINTS-Animation-FormationsAndCombinedMotion.md](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md) - text along paths, trains, path queries and combined motions
- [BLUEPRINTS-Animation-VectorSceneAndCoverageText.md](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md) - gradients, strokes and dashes drawn straight on the VectorScene
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Colour ramps and gradient fills

### Sample a colour ramp and build a gradient fill that matches it

**Also seen in.** time_keys.rs (`at_with_alpha` colouring hundreds of lines),
noise.rs (a ramp sampled into the stops of a noise fill)

**When you want this.** One palette has to colour both individual things (a
marker, a particle, the k-th of many lines) and continuous areas (a bar, a
background). A `ColorRamp` gives you the colour at any fraction, and its own
stops make a `LinearGradientFill` that interpolates the same way, so the two
always agree.

**The shape.** `ColorRamp::from_colors` spaces colours evenly; `ColorRamp::new`
takes explicit `ColorStop`s, and two stops at one position make a hard edge.
`ramp.at(t)` samples it; `ramp.get_stops()` hands its stops to
`LinearGradientFill::new`, which `RectangleShape::with_fill` paints with.
`Color::to_rgba32` reads the channels back.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ramps.rs
        let stop = |p: f32, c: Color| ColorStop::new(p, c).unwrap();
        let ramps = vec![
            ("Venus thread: rose, copper, violet", ColorRamp::from_colors(&[Color::from_rgb(246, 112, 168), Color::from_rgb(232, 146, 92), Color::from_rgb(156, 122, 248)]).unwrap()),
            ("Sunset: five evenly spaced stops", ColorRamp::from_colors(&[Color::from_rgb(20, 24, 82), Color::from_rgb(120, 40, 140), Color::from_rgb(232, 72, 96), Color::from_rgb(255, 160, 64), Color::from_rgb(255, 236, 160)]).unwrap()),
            ("Alpha: opaque teal to transparent", ColorRamp::from_colors(&[Color::from_rgba(40, 200, 190, 255), Color::from_rgba(40, 200, 190, 0)]).unwrap()),
            ("Hard edges: stops sharing a position", ColorRamp::new(&[
                stop(0.0, Color::from_rgb(230, 60, 60)), stop(0.33, Color::from_rgb(230, 60, 60)),
                stop(0.33, Color::from_rgb(240, 200, 40)), stop(0.66, Color::from_rgb(240, 200, 40)),
                stop(0.66, Color::from_rgb(60, 120, 230)), stop(1.0, Color::from_rgb(60, 120, 230)),
            ]).unwrap()),
        ];
```

The ramp sampled into thin bars, and the same ramp as one gradient fill:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ramps.rs
            let cell = STRIP_WIDTH / SAMPLES as f32;
            for i in 0..SAMPLES {
                let t = (i as f64 + 0.5) / SAMPLES as f64;
                strips.add_shape(filled(STRIP_LEFT + (i as f32 * cell), top + 24.0, cell + 0.5, STRIP_HEIGHT, ramp.at(t)));
            }
            let fill = LinearGradientFill::new(PointF::new(STRIP_LEFT, 0.0), PointF::new(STRIP_LEFT + STRIP_WIDTH, 0.0), &ramp.get_stops(), GradientSpread::Pad).unwrap();
            strips.add_shape(RectangleShape::with_fill(STRIP_LEFT, top + 30.0 + STRIP_HEIGHT, STRIP_WIDTH, STRIP_HEIGHT, fill.into(), 0.0).unwrap());
```

Reading a colour back as bytes for a label:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ramps.rs
            let [red, g, b, a] = ramp.at(t).to_rgba32();
```

A ramp with a different alpha per use:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/time_keys.rs
            let color = ramp.at_with_alpha(k as f64 / THREAD_COUNT as f64, if flash { 255 } else { 90 });
```

**Watch for.**
- Ramps and gradient fills both interpolate straight sRGB colour and straight
  alpha by default; that is why the two strips match. A ramp that fades to
  transparent shows its alpha only over something - the scene draws a
  checkerboard under each strip.
- `ColorStop::new` returns an `Option` (it refuses a position outside 0..1).

**See also.** "Paint shapes and text with linear and radial gradient fills"; the
AGENT-README section GRADIENTS AND FADES.

### Paint shapes and text with linear and radial gradient fills

**Also seen in.** fade.rs (a sky and a sun), light.rs (a night sky),
transitions.rs (card backgrounds), particles.rs (a sky), morph.rs (a radial fill
on a morphing path)

**When you want this.** Flat colours are not enough: a sky, a glowing orb, a
spotlight on an ellipse, a shine sweeping across a title. Gradient fills paint
any filled shape - rectangles, circles, ellipses, polygons and text.

**The shape.** `LinearGradientFill::new(start, end, &stops, spread)` and
`RadialGradientFill::new(centre, radius, &stops, spread)` (or `from_colors` with
just two colours) are made in the session's calibrated units. Each shape type has
a `with_fill` constructor that takes `fill.into()`. Fills are immutable, so a
moving gradient is a new fill on a new shape every frame, added to a layer that
the frame clears first.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/gradients.rs
        // A rounded rectangle whose gradient direction turns.
        let angle = seconds * 0.9;
        let center = PointF::new(230.0, 265.0);
        let direction = PointF::new(angle.cos() as f32 * 170.0, angle.sin() as f32 * 170.0);
        let fill = LinearGradientFill::new(PointF::new(center.x - direction.x, center.y - direction.y), PointF::new(center.x + direction.x, center.y + direction.y), &aurora(), GradientSpread::Pad).unwrap();
        moving.add_shape(RectangleShape::with_fill(50.0, 145.0, 360.0, 240.0, fill.into(), 24.0).unwrap());

        // The three spread modes, with a short gradient sliding along each bar.
        let offset = (Easing::sine_in_out((seconds % 4.0) / 4.0) * 120.0) as f32;
        for (i, spread) in [GradientSpread::Pad, GradientSpread::Repeat, GradientSpread::Reflect].into_iter().enumerate() {
            let y = 430.0 + (i as f32 * 80.0);
            let fill = LinearGradientFill::new(PointF::new(150.0 + offset, 0.0), PointF::new(210.0 + offset, 0.0), &[stop(0.0, Color::from_rgb(255, 190, 70)), stop(1.0, Color::from_rgb(120, 40, 160))], spread).unwrap();
            moving.add_shape(RectangleShape::with_fill(50.0, y, 360.0, 44.0, fill.into(), 6.0).unwrap());
        }

        // A glowing orb: a radial gradient whose highlight circles the centre, inside a pulsing halo.
        let pulse = Easing::sine_in_out(0.5 + (0.5 * (seconds * 2.2).sin())) as f32;
        let orb = PointF::new(645.0, 320.0);
        let halo = 150.0 + (40.0 * pulse);
        let halo_fill = RadialGradientFill::new(orb, halo, &[stop(0.55, Color::from_rgba(255, 200, 120, 150)), stop(1.0, Color::from_rgba(255, 200, 120, 0))], GradientSpread::Pad).unwrap();
        moving.add_shape(CircleShape::with_fill(orb.x, orb.y, halo, halo_fill.into()).unwrap());
        let highlight = PointF::new(orb.x + ((seconds * 1.4).cos() as f32 * 45.0), orb.y + ((seconds * 1.4).sin() as f32 * 45.0));
        let orb_fill = RadialGradientFill::new(highlight, 150.0, &[stop(0.0, Color::from_rgb(255, 250, 230)), stop(0.35, Color::from_rgb(255, 170, 70)), stop(1.0, Color::from_rgb(150, 40, 30))], GradientSpread::Pad).unwrap();
        moving.add_shape(CircleShape::with_fill(orb.x, orb.y, 90.0, orb_fill.into()).unwrap());

        // An ellipse lit by a radial "spotlight" that sweeps along it.
        let spot = PointF::new(645.0 + ((seconds * 1.1).sin() as f32 * 130.0), 610.0);
        let spot_fill = RadialGradientFill::from_colors(spot, 120.0, Color::from_rgb(230, 240, 255), Color::from_rgb(30, 50, 110)).unwrap();
        moving.add_shape(EllipseShape::with_fill(645.0, 610.0, 165.0, 55.0, spot_fill.into()).unwrap());
```

A polygon and a line of text painted by gradients; the text's gradient slides
across it each frame:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/gradients.rs
        let star_fill = LinearGradientFill::new(PointF::new(920.0, 170.0), PointF::new(1200.0, 450.0), &aurora(), GradientSpread::Pad).unwrap();
        moving.add_shape(PolylineShape::with_fill(&star, star_fill.into()).unwrap());
        let sweep = ((seconds % 3.0) / 3.0 * 600.0) as f32 - 100.0;
        let text_fill = LinearGradientFill::new(
            PointF::new(860.0 + sweep, 0.0),
            PointF::new(1010.0 + sweep, 0.0),
            &[stop(0.0, Color::from_rgb(120, 170, 255)), stop(0.5, Color::from_rgb(255, 255, 255)), stop(1.0, Color::from_rgb(120, 170, 255))],
            GradientSpread::Pad,
        )
        .unwrap();
        moving.add_shape(TextShape::with_fill("GRADIENT", 1060.0, 600.0, 78.0, &fonts, text_fill.into(), TextShapeOptions { align: TextAlign::Center, tracking: 0.02, ..TextShapeOptions::default() }).unwrap());
```

**Watch for.**
- Gradients interpolate straight sRGB, but the renderer composites in linear
  light, so an alpha that falls linearly to 0 can end in a visible edge. The
  AGENT-README advises easing the alpha down with more stops for a clean fade.
- A first stop past 0 (or a last stop before 1) holds its colour out to the end
  of the gradient - the halo above starts at 0.55 for that reason.

**See also.** "Sample a colour ramp and build a gradient fill that matches it";
the AGENT-README section GRADIENTS AND FADES.

## Paths: drawing on, travelling, morphing and combining

### Draw a path on with TrimEnd and send a marker along it on the same track

**Also seen in.** motion_path.rs (bind_along_path)

**When you want this.** A signature writes itself, an underline follows, and a
glowing nib travels with the tip of the line as it is drawn.

**The shape.** `PathGeometry::parse` reads SVG path data (a constant of the
scene). A `PathShape` made
`with_style` (a `PathStrokeStyle` width, a colour) starts with `set_trim_end(0.0)`
and is drawn with `session.draw_path`, which returns its id. A float track bound
to `AnimatedProperty::TrimEnd` writes it. The SAME track handed to
`bind_along_path` with the same geometry puts the nib's anchor where the line
ends, so the nib never leaves the tip.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/draw_on.rs
        let flourish = PathGeometry::parse(FLOURISH).unwrap();
        session.draw_path(PathShape::with_style(flourish.clone(), style(1.5), Some(Color::from_rgba(132, 138, 164, 60)), None, None));
        let mut signature = PathShape::with_style(flourish.clone(), style(7.0), Some(Color::from_rgb(120, 180, 255)), None, None);
        signature.set_trim_end(0.0).unwrap();
        let signature = session.draw_path(signature);
        let writing = floats(&[(0.3, 0.0, L), (5.0, 1.0, EasingKind::SineInOut)]);
        session.animations_mut().bind(signature, AnimatedProperty::TrimEnd, writing.clone()).unwrap();
        let mut underline = PathShape::with_style(PathGeometry::parse("M 170 400 C 450 380, 800 390, 1110 370").unwrap(), style(4.0), Some(ACCENT), None, None);
        underline.set_trim_end(0.0).unwrap();
        let underline = session.draw_path(underline);
        session.animations_mut().bind(underline, AnimatedProperty::TrimEnd, floats(&[(5.0, 0.0, L), (6.0, 1.0, EasingKind::CubicOut)])).unwrap();
        let mut nib = DrawingGroup::new(None);
        nib.add(disc(0.0, 0.0, 7.0, Some(Color::WHITE)));
        let nib = session.draw_shape(nib);
        session.find_element_mut(nib).unwrap().set_effects(Some(DrawingEffects::glow(18.0, Color::from_rgba(120, 180, 255, 255), 1.6).unwrap()));
        session.animations_mut().bind_along_path(nib, &flourish, writing, PathTravelOptions::default()).unwrap();
        session.animations_mut().bind(nib, AnimatedProperty::Opacity, floats(&[(0.2, 0.0, L), (0.4, 1.0, L), (4.9, 1.0, L), (5.3, 0.0, L)])).unwrap();
```

The stroke style helper:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/draw_on.rs
fn style(width: f32) -> PathStrokeStyle {
    PathStrokeStyle::new(width, PathStrokeStyleOptions::default()).unwrap()
}
```

**Watch for.**
- Trims are fractions (0..1) of the path's LENGTH, not of its parameter, so an
  eased track writes at an eased pace along the line.
- The nib is drawn around (0, 0): `bind_along_path` places the element's anchor
  on the path.
- A faint full-length copy of the path under the trimmed one shows where the line
  is going.

**See also.** "Make a loading ring, a running piece and marching ants from trims
and dash offsets"; "Move elements along a path and read the tangent back"; "Give
an element a shadow, a glow or a blur and animate it"; the AGENT-README
section PATHS.

### Make a loading ring, a running piece and marching ants from trims and dash offsets

**When you want this.** Busy indicators and selection outlines: a ring whose two
ends chase each other while it turns, a fixed-length piece running round a
shape, and a dashed outline whose dashes march.

**The shape.** `TrimStart`, `TrimEnd` and `TrimOffset` are all bindable. Two
looping tracks on the start and end make the ends chase; a linear track on the
offset turns the whole piece (the offset wraps round a closed path). Marching
ants are an `AnimatedShape` that rebuilds the dashed `PathShape` each moment with
`dashes.with_dash_offset(..)` from the time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/draw_on.rs
        // The loading ring: the ends chase each other while the whole piece turns.
        session.draw_circle(180.0, 590.0, 60.0, Some(10.0), Some(Color::from_rgba(255, 176, 72, 40)), false).unwrap();
        let ring = session.draw_path(PathShape::with_style(PathGeometry::circle(PointF::new(180.0, 590.0), 60.0), style(10.0), Some(ACCENT), None, None));
        let head = floats(&[(0.0, 0.05, L), (0.9, 0.75, EasingKind::CubicInOut), (1.8, 0.8, L)]).with_loop_mode(TrackLoopMode::Loop);
        let tail = floats(&[(0.0, 0.0, L), (0.9, 0.05, L), (1.8, 0.75, EasingKind::CubicInOut)]).with_loop_mode(TrackLoopMode::Loop);
        let mut a = session.animations_mut();
        a.bind(ring, AnimatedProperty::TrimEnd, head).unwrap();
        a.bind(ring, AnimatedProperty::TrimStart, tail).unwrap();
        a.bind(ring, AnimatedProperty::TrimOffset, floats(&[(0.0, 0.0, L), (8.0, 3.0, L)])).unwrap();
        // A fixed piece running round a star: start 0, end 0.3, the offset turning.
        let star = PathGeometry::star(PointF::new(640.0, 600.0), 95.0, 42.0, 5, 0.0).unwrap();
        session.draw_path(PathShape::with_style(star.clone(), style(2.0), Some(Color::from_rgba(132, 138, 164, 90)), None, None));
        let mut runner = PathShape::with_style(star, PathStrokeStyle::new(8.0, PathStrokeStyleOptions { cap: PathStrokeCap::Round, join: PathStrokeJoin::Round, ..PathStrokeStyleOptions::default() }).unwrap(), Some(Color::from_rgb(140, 230, 160)), None, None);
        runner.set_trim_end(0.3).unwrap();
        let runner = session.draw_path(runner);
        session.animations_mut().bind(runner, AnimatedProperty::TrimOffset, floats(&[(0.0, 0.0, L), (8.0, 2.0, L)])).unwrap();
        // Marching ants: a dashed rounded rectangle rebuilt for each moment with a moving dash offset.
        let rounded = PathGeometry::rounded_rectangle(RectangleF::new(1010.0, 520.0, 200.0, 140.0), 18.0);
        let dashes = PathStrokeStyle::new(4.0, PathStrokeStyleOptions { cap: PathStrokeCap::Butt, join: PathStrokeJoin::Round, miter_limit: 4.0, dash_pattern: Some(vec![14.0, 9.0]), dash_offset: 0.0, ..Default::default() }).unwrap();
        session.draw_shape(AnimatedShape::new(move |t| Some(PathShape::with_style(rounded.clone(), dashes.with_dash_offset(((-t * 46.0) % 23.0) as f32), Some(INK), None, None).into()), 0.0));
```

**Watch for.**
- A trimmed piece across the start of a single closed contour is drawn as one
  piece (the offset wraps round).
- The ants' offset is taken modulo the dash period (14 + 9 = 23), so the value
  stays small however long the scene plays.
- `PathGeometry::circle`, `star`, `rounded_rectangle` and the other builders
  start and run the way a draw-on expects; a trim starts where the builder
  starts the contour.

**See also.** "Draw a path on with TrimEnd and send a marker along it on the same
track"; the AGENT-README section PATHS.

### Move elements along a path and read the tangent back

**Also seen in.** draw_on.rs (the nib)

**When you want this.** Something travels a route: a ball along a figure eight,
a dart that turns to face where it is going, a car that drives a rounded track
and slows into the ends. You may also want the direction of travel and the
distance covered for a read-out or for another effect.

**The shape.** `PathGeometryBuilder` builds the eight from cubic curves;
`PathGeometry::rounded_rectangle` makes the track. `session.animations_mut()
.bind_along_path(id, &path, progress_track, PathTravelOptions)` places the
element's anchor at the progress fraction along the path, turned along it when
`orient_to_path` is true. `path.get_point_at(fraction)` returns a `PathPoint`
(position, unit tangent, distance, `angle()` in degrees), and `get_length()` the
whole length - reading the same track the binding uses keeps them in step.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_path.rs
        // A figure eight from two loops of cubic curves.
        let eight = PathGeometryBuilder::new()
            .move_to(360.0, 410.0)
            .cubic_to(p(460.0, 280.0), p(640.0, 300.0), p(640.0, 410.0))
            .cubic_to(p(640.0, 520.0), p(460.0, 540.0), p(360.0, 410.0))
            .cubic_to(p(260.0, 280.0), p(80.0, 300.0), p(80.0, 410.0))
            .cubic_to(p(80.0, 520.0), p(260.0, 540.0), p(360.0, 410.0))
            .close()
            .build();
        let track = PathGeometry::rounded_rectangle(RectangleF::new(780.0, 200.0, 420.0, 380.0), 120.0);
```

A ball (not turned), whose progress track jumps from 1 back to 0 at one time to
keep going round; a dart turned along the path:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_path.rs
        let dart_progress = floats(&[(0.0, 0.0, L), (4.0, 1.0, L)]).with_loop_mode(TrackLoopMode::Loop);
        let ball = session.draw_circle(0.0, 0.0, 11.0, None, Some(Color::from_rgb(120, 180, 255)), true).unwrap();
        let mut ball_track = FloatTrack::new();
        ball_track.add(0.0, 0.5, L).unwrap();
        ball_track.add(2.0, 1.0, L).unwrap();
        ball_track.add(2.0, 0.0, L).unwrap();
        ball_track.add(4.0, 0.5, L).unwrap();
        session.animations_mut().bind_along_path(ball, &eight, ball_track.with_loop_mode(TrackLoopMode::Loop), PathTravelOptions::default()).unwrap();
        let dart = session.draw_shape(polygon(&[p(24.0, 0.0), p(-14.0, -13.0), p(-6.0, 0.0), p(-14.0, 13.0)], Some(ACCENT)));
        session.find_element_mut(dart).unwrap().set_effects(Some(DrawingEffects::drop_shadow(PointF::new(6.0, 8.0), 6.0, Color::from_rgba(0, 0, 0, 150)).unwrap()));
        session.animations_mut().bind_along_path(dart, &eight, dart_progress.clone(), PathTravelOptions { orient_to_path: true, ..PathTravelOptions::default() }).unwrap();
```

A group driven round the track with an eased progress:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_path.rs
        let mut car = DrawingGroup::new(None);
        car.add(fill_rect(-30.0, -15.0, 60.0, 30.0, Some(Color::from_rgb(230, 80, 90)), 8.0));
        car.add(fill_rect(4.0, -11.0, 16.0, 22.0, Some(Color::from_rgb(160, 210, 255)), 4.0));
        car.add(disc(26.0, -9.0, 3.0, Some(Color::from_rgb(255, 240, 160))));
        car.add(disc(26.0, 9.0, 3.0, Some(Color::from_rgb(255, 240, 160))));
        let car = session.draw_shape(car);
        session.animations_mut().bind_along_path(car, &track, floats(&[(0.0, 0.0, L), (8.0, 1.0, EasingKind::SineInOut)]), PathTravelOptions { orient_to_path: true, ..PathTravelOptions::default() }).unwrap();
```

The tangent at the dart, read from the same path and track:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_path.rs
        self.session.set_time(seconds);
        // The tangent at the dart, read from the same path and progress the binding uses.
        let point = self.eight.get_point_at(self.dart_progress.evaluate(seconds).unwrap_or(0.0));
        let length = self.eight.get_length();
        let fonts = self.fonts.clone();
        let now = self.session.get_layer_mut("Now").unwrap();
        now.clear();
        let q = point.position;
        now.add_shape(ArrowShape::new(q.x, q.y, q.x + (point.tangent.x * 70.0), q.y + (point.tangent.y * 70.0), ArrowShapeOptions { stroke_thickness: 2.0, color: Some(Color::from_rgba(236, 236, 244, 170)), head_length: Some(12.0) }).unwrap());
        label(now, &fonts, &format!("distance {:6.1} of {:.1}    heading {:6.1} deg", point.distance, length, point.angle()), 60.0, 640.0, 16.0, INK, TextAlign::Left);
```

**Watch for.**
- Draw a travelling element around (0, 0): the anchor is what goes on the path.
  The sample's dart points along +x, which `orient_to_path` turns along the
  tangent; `PathTravelOptions` also has a `rotation_offset`.
- Two keys at the same time make a jump (1 back to 0 here) without a visible
  backwards sweep.
- Arc lengths are measured to about 1e-4 units on curves; straight segments are
  exact.
- A dashed `PathStrokeStyle` (`dash_pattern`) dashes a guide line as it is drawn
  - the eight's guide uses one.

**See also.** "Draw a path on with TrimEnd and send a marker along it on the same
track"; the AGENT-README section PATHS.

### Morph between shapes and between glyph outlines

**When you want this.** A circle becomes a star, then a heart, then a rounded
square; a countdown's digits melt into one another. Each step is one morph,
shown only during its own stretch of time.

**The shape.** `PathMorph::new(from, to, 0)` pairs the two paths' contours,
resamples them by length and lines up their start and direction.
`PathShape::with_morph(morph, fraction, style, stroke colour, ..., fill)` draws it
with an outline and a fill; `AnimatedProperty::MorphFraction` is bound to a
track. Each step is given a time window so only one shows at a time. Glyph
outlines come from `TextShape::get_outline()`, so digits of any registered font
can be morphed; `morph.get_path(fraction)` gives the in-between path itself.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/morph.rs
fn window(i: usize, last: usize) -> (Option<f64>, Option<f64>) {
    (if i == 0 { None } else { Some(i as f64 * STEP) }, if i == last { None } else { Some((i + 1) as f64 * STEP) })
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/morph.rs
        let center = PointF::new(330.0, 390.0);
        let circle = PathGeometry::circle(center, 170.0);
        let star = PathGeometry::star(center, 200.0, 85.0, 5, 0.0).unwrap();
        let heart = PathGeometry::parse("M 330 560 C 120 430, 130 230, 260 230 C 300 230, 320 260, 330 285 C 340 260, 360 230, 400 230 C 530 230, 540 430, 330 560 Z").unwrap();
        let square = PathGeometry::rounded_rectangle(RectangleF::new(170.0, 230.0, 320.0, 320.0), 40.0);
        let fill = RadialGradientFill::from_colors(PointF::new(290.0, 330.0), 280.0, Color::from_rgb(255, 214, 120), Color::from_rgb(214, 70, 110)).unwrap();
        let outline = PathStrokeStyle::new(4.0, PathStrokeStyleOptions::default()).unwrap();
        session.add_layer("Shapes", INK);
        let chain = [circle.clone(), star, heart, square, circle];
        for i in 0..chain.len() - 1 {
            let morph = PathMorph::new(chain[i].clone(), chain[i + 1].clone(), 0).unwrap();
            let shape = PathShape::with_morph(morph, 0.0, outline.clone(), Some(Color::from_rgb(255, 240, 220)), None, Some(fill.clone().into())).unwrap();
            let (start, end) = window(i, chain.len() - 2);
            let id = session.draw_shape(DrawingShape::from(shape).with_time_window(start, end));
            session.animations_mut().bind(id, AnimatedProperty::MorphFraction, floats(&[((i as f64 * STEP) + 0.4, 0.0, L), (((i + 1) as f64 * STEP) - 0.2, 1.0, EasingKind::CubicInOut)])).unwrap();
        }
```

Digits from the registered font's glyph outlines, and the in-between's points
shown as dots while each step morphs:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/morph.rs
        let glyphs: Vec<PathGeometry> = ["3", "2", "1", "0"].iter().map(|t| TextShape::new(t, 950.0, 540.0, 360.0, fonts, TextShapeOptions { align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap().get_outline()).collect();
        for i in 0..glyphs.len() - 1 {
            let morph = Rc::new(PathMorph::new(glyphs[i].clone(), glyphs[i + 1].clone(), 0).unwrap());
            let shape = PathShape::with_morph((*morph).clone(), 0.0, PathStrokeStyle::new(5.0, PathStrokeStyleOptions::default()).unwrap(), Some(Color::from_rgb(120, 180, 255)), None, None).unwrap();
            let (start, end) = window(i, glyphs.len() - 2);
            let id = session.draw_shape(DrawingShape::from(shape).with_time_window(start, end));
            let progress = floats(&[((i as f64 * STEP) + 0.6, 0.0, L), (((i + 1) as f64 * STEP) - 0.1, 1.0, EasingKind::QuartInOut)]);
            session.animations_mut().bind(id, AnimatedProperty::MorphFraction, progress.clone()).unwrap();
            // The resampled points of this step's in-between, as small dots (shown while it morphs).
            let dots = AnimatedShape::new(
                move |t| {
                    let fraction = progress.evaluate(t).unwrap_or(0.0);
                    if fraction <= 0.0 || fraction >= 1.0 {
                        return None;
                    }
                    let mut group = DrawingGroup::new(Some(Color::from_rgba(255, 176, 72, 200)));
                    let in_between = morph.get_path(fraction);
                    for (k, el) in in_between.bez_path().elements().iter().enumerate() {
                        if k % 20 == 0 {
                            if let Some(end) = el.end_point() {
                                group.add(disc(end.x as f32, end.y as f32, 4.0, None));
                            }
                        }
                    }
                    Some(group.into())
                },
                0.0,
            );
            session.draw_shape(DrawingShape::from(dots).with_time_window(start, end));
        }
```

**Watch for.**
- The first window has no start and the last no end, so the chain covers the
  whole scene with no gap before the first or after the last step.
- Where the two paths have different numbers of contours (a "0" has two, a "1"
  one), the missing contour grows from the other's mean point.
- A track (in its default Hold mode) gives its first key's value before that key
  and its last key's after it, so each step holds its start shape, morphs, then
  holds its end.
- The dots call `morph.get_path` once per frame, and only while a step is between
  0 and 1; outside that the closure returns `None` before doing any work.

**See also.** "Add elements once with time windows and let the time decide what
exists" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; the AGENT-README
section PATHS (PathMorph).

### Combine paths as areas: union, intersect, subtract, exclusive or

**When you want this.** A shape is the result of other shapes - a star with
a bite out of it, the overlap of two shapes, a cut-out - possibly changing
every frame as the inputs move.

**The shape.** `PathGeometry::union`, `intersect`, `subtract` and
`exclusive_or` take the other geometry and a tolerance (`None` is a quarter
unit). The result may be empty; check `is_empty()` before adding it. An
`AnimatedShape` closure recomputes the combination for each time, so the
inputs can move.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_combine.rs
/// One boolean combination of a star and a circle that slides across it.
fn combined(operation: usize, cx: f32, t: f64) -> Option<DrawingShape> {
    let star = PathGeometry::star(PointF::new(cx, 226.0), 92.0, 40.0, 5, 0.0).ok()?;
    let offset = -72.0 + 144.0 * ping_pong(t, 4.0) as f32;
    let circle = PathGeometry::circle(PointF::new(cx + offset, 226.0), 56.0);
    let result = match operation {
        0 => star.union(&circle, None),
        1 => star.intersect(&circle, None),
        2 => star.subtract(&circle, None),
        _ => star.exclusive_or(&circle, None),
    }
    .ok()?;
    let mut group = DrawingGroup::new(None);
    if !result.is_empty() {
        group.add(filled(result, RESULT));
    }
    group.add(outlined(star, 1.5, INPUT));
    group.add(outlined(circle, 1.5, INPUT));
    Some(group.into())
}
```

Drawn once per operation, recomputed every frame:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_combine.rs
        session.add_layer("Art", INK);
        for i in 0..OPERATIONS.len() {
            let cx = 40.0 + i as f32 * 305.0 + 140.0;
            session.draw_shape(AnimatedShape::new(move |t| combined(i, cx, t), 0.0));
        }
```

**Watch for.**
- The result is closed polygons of lines on a 1/1024-unit grid; a draw-on or
  morph of a combined path may start at a different point than you expect.
- Coordinates must stay within a million units.

**See also.** AGENT-README "PATH COMBINING AND PATH QUERIES".

### Turn a stroke into a fillable outline while it draws on

**When you want this.** A stroke should be filled with a gradient, masked,
combined or outlined like an area. `to_stroke_outline(&style, tol)` gives the
area a stroke covers - caps, joins and dashes included - as a path you fill.
Combined with `trim(0, end, 0)` it draws on.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_combine.rs
        // Stroke to outline while it draws on.
        let signature = PathGeometry::parse(SIGNATURE).unwrap();
        session.draw_path(outlined(signature.clone(), 1.2, Color::from_rgba(132, 138, 164, 120)));
        let gradient = LinearGradientFill::from_colors(PointF::new(60.0, 400.0), PointF::new(610.0, 560.0), Color::from_rgb(120, 200, 255), Color::from_rgb(236, 90, 160)).unwrap();
        let style = PathStrokeStyle::new(26.0, PathStrokeStyleOptions { cap: PathStrokeCap::Round, join: PathStrokeJoin::Miter, ..PathStrokeStyleOptions::default() }).unwrap();
        session.draw_shape(AnimatedShape::new(
            move |t| {
                let end = ((t % 4.0) / 3.0).clamp(0.02, 1.0) as f32;
                let outline = signature.trim(0.0, end, 0.0).ok()?.to_stroke_outline(&style, None).ok()?;
                let mut group = DrawingGroup::new(None);
                group.add(PathShape::with_fill(outline.clone(), gradient.clone().into()));
                group.add(outlined(outline, 1.2, Color::from_rgba(255, 255, 255, 220)));
                Some(group.into())
            },
            0.0,
        ));
```

### Inflate and deflate a shape

**When you want this.** Offset rings round a shape, a growing halo, a shape
that swells and shrinks. `inflate(distance, PathInflateOptions {...})` grows a
shape by a distance (negative shrinks it), with the join and miter limit of a
stroke.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_combine.rs
        // Inflate and deflate.
        let star = PathGeometry::star(PointF::new(960.0, 470.0), 72.0, 34.0, 6, 0.0).unwrap();
        for ring in [-14.0, 14.0, 30.0] {
            session.draw_path(outlined(star.inflate(ring, PathInflateOptions::default()).unwrap(), 1.2, Color::from_rgba(132, 138, 164, 130)));
        }
        let text_fonts = fonts.clone();
        session.draw_shape(AnimatedShape::new(
            move |t| {
                let d = distance(t);
                let mut group = DrawingGroup::new(None);
                let grown = star.inflate(d, PathInflateOptions { join: PathStrokeJoin::Miter, miter_limit: 2.0, ..PathInflateOptions::default() }).ok()?;
                if !grown.is_empty() {
                    group.add(filled(grown, Color::from_rgba(255, 176, 72, 230)));
                }
                group.add(outlined(star.clone(), 2.0, INK));
                let sign = if d > 0.0 { "+" } else if d < 0.0 { "-" } else { "" };
                group.add(TextShape::new(&format!("Inflate({sign}{:.1}, Miter, 2)", d.abs()), 1088.0, 466.0, 15.0, &text_fonts, TextShapeOptions { color: Some(RESULT), ..TextShapeOptions::default() }).ok()?);
                Some(group.into())
            },
            0.0,
        ));
```

**Watch for.** A large negative distance leaves nothing; the scene checks
`is_empty()` before filling.

## Shadows, glows, blurs and whole-layer passes

### Give an element a shadow, a glow or a blur and animate it

**Also seen in.** draw_on.rs (a glow on the travelling nib) and motion_path.rs (a
drop shadow on the dart), both set after drawing through
`session.find_element_mut(id).set_effects(..)`

**When you want this.** A card lifts off the page with a shadow that grows
and softens, a star glows and changes colour, two shapes trade focus. The
effects are GPU passes on any element, group or layer, and every parameter
can be bound to a track.

**The shape.** `DrawingEffects::drop_shadow(offset, blur_radius, color)`,
`DrawingEffects::glow(radius, color, strength)` and the blur go on a shape
with `DrawingShape::from(shape).with_effects(...)`. The id that `draw_shape`
returns takes bindings to `ShadowOffset`, `ShadowBlurRadius`, `ShadowColor`,
`GlowRadius`, `GlowColor` and `BlurRadius`. An element with no effects starts
from none, so binding `BlurRadius` on a plain circle is enough for a focus
pull.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/effects.rs
        // The lifting card.
        let mut card = DrawingGroup::new(None);
        card.add(fill_rect(100.0, 170.0, 260.0, 180.0, Some(Color::from_rgb(250, 248, 244)), 14.0));
        card.add(disc(150.0, 220.0, 26.0, Some(Color::from_rgb(255, 176, 72))));
        card.add(TextShape::new("Lift", 192.0, 232.0, 34.0, fonts, TextShapeOptions { color: Some(Color::from_rgb(40, 40, 60)), ..TextShapeOptions::default() }).unwrap());
        card.add(fill_rect(126.0, 280.0, 208.0, 10.0, Some(Color::from_rgb(210, 210, 220)), 5.0));
        card.add(fill_rect(126.0, 302.0, 150.0, 10.0, Some(Color::from_rgb(210, 210, 220)), 5.0));
        let card = session.draw_shape(DrawingShape::from(card).with_effects(DrawingEffects::drop_shadow(PointF::new(0.0, 4.0), 6.0, Color::from_rgba(0, 0, 0, 120)).unwrap()));
        let mut a = session.animations_mut();
        a.bind(card, AnimatedProperty::Position, loop_track(&[(0.0, 0.0, 10.0, L), (2.0, 0.0, -14.0, EasingKind::SineInOut), (4.0, 0.0, 10.0, EasingKind::SineInOut)])).unwrap();
        a.bind(card, AnimatedProperty::ShadowOffset, loop_track(&[(0.0, 0.0, 4.0, L), (2.0, 6.0, 30.0, EasingKind::SineInOut), (4.0, 0.0, 4.0, EasingKind::SineInOut)])).unwrap();
        a.bind(card, AnimatedProperty::ShadowBlurRadius, floats(&[(0.0, 6.0, L), (2.0, 34.0, EasingKind::SineInOut), (4.0, 6.0, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::Loop)).unwrap();
        a.bind(card, AnimatedProperty::ShadowColor, ColorTrack::from_keys(&[(0.0, Color::from_rgba(0, 0, 0, 130), L), (2.0, Color::from_rgba(0, 0, 0, 80), EasingKind::SineInOut), (4.0, Color::from_rgba(0, 0, 0, 130), EasingKind::SineInOut)]).unwrap().with_loop_mode(TrackLoopMode::Loop)).unwrap();

        // The glowing star.
        let star = PathShape::with_fill(PathGeometry::star(PointF::new(640.0, 265.0), 95.0, 42.0, 5, 0.0).unwrap(), RadialGradientFill::from_colors(PointF::new(640.0, 255.0), 100.0, Color::from_rgb(255, 250, 220), Color::from_rgb(255, 190, 60)).unwrap().into());
        let star = session.draw_shape(DrawingShape::from(star).with_effects(DrawingEffects::glow(16.0, Color::from_rgb(255, 140, 40), 1.5).unwrap()));
        let mut a = session.animations_mut();
        a.bind(star, AnimatedProperty::GlowRadius, floats(&[(0.0, 10.0, L), (1.0, 44.0, EasingKind::SineInOut), (2.0, 10.0, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::Loop)).unwrap();
        a.bind(star, AnimatedProperty::GlowColor, ColorTrack::from_keys(&[(0.0, Color::from_rgb(255, 140, 40), L), (4.0, Color::from_rgb(255, 60, 160), EasingKind::SineInOut), (8.0, Color::from_rgb(255, 140, 40), EasingKind::SineInOut)]).unwrap()).unwrap();

        // The focus pull.
        let back = session.draw_circle(1000.0, 250.0, 80.0, None, Some(Color::from_rgb(90, 150, 230)), true).unwrap();
        let front = session.draw_rectangle(1030.0, 230.0, 150.0, 120.0, None, Some(Color::from_rgb(240, 110, 90)), true, 12.0).unwrap();
        let mut a = session.animations_mut();
        a.bind(back, AnimatedProperty::BlurRadius, floats(&[(0.0, 0.0, L), (1.5, 0.0, L), (3.0, 22.0, EasingKind::SineInOut), (5.5, 22.0, L), (7.0, 0.0, EasingKind::SineInOut)])).unwrap();
        a.bind(front, AnimatedProperty::BlurRadius, floats(&[(0.0, 22.0, L), (1.5, 22.0, L), (3.0, 0.0, EasingKind::SineInOut), (5.5, 0.0, L), (7.0, 22.0, EasingKind::SineInOut)])).unwrap();
```

**Watch for.**
- Effect sizes are in the element's own units and follow its scale, its
  groups', its layer's, the camera zoom and the canvas size.
- Order and meaning: content over glow over shadow; a radius is twice the
  Gaussian's standard deviation.
- Effects cost GPU passes; RenderStats' `offscreen` and `passes` show what a
  frame spent.

**See also.** "Put one shadow under a whole layer and bind it by layer name";
"Keep a shadow's direction fixed while the element turns"; AGENT-README "MASKS
AND EFFECTS" and "THE COST OF EFFECTS AND MASKS".

### Put one shadow under a whole layer and bind it by layer name

**When you want this.** Several shapes and a line of text should cast one
shared shadow, as if printed on one sheet. Effects on a layer apply to
everything on it together; the layer is addressed in bindings with
`BindingTarget::layer(name)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/effects.rs
        // One shadow for a whole layer.
        let blue = Color::from_rgb(70, 110, 200);
        session.add_layer("Titled", blue);
        session.draw_text("Shadows", 70.0, 560.0, 84.0, TextShapeOptions { color: Some(blue), ..TextShapeOptions::default() }).unwrap();
        session.draw_circle(505.0, 530.0, 40.0, None, Some(Color::from_rgb(255, 176, 72)), true).unwrap();
        session.draw_rectangle(565.0, 495.0, 70.0, 70.0, None, Some(Color::from_rgb(140, 210, 160)), true, 8.0).unwrap();
        session.draw_line(80.0, 610.0, 630.0, 610.0, Some(8.0), Some(blue)).unwrap();
        session.get_layer_mut("Titled").unwrap().set_effects(Some(DrawingEffects::drop_shadow(PointF::new(8.0, 10.0), 8.0, Color::from_rgba(30, 20, 60, 150)).unwrap()));
        session.animations_mut().bind(BindingTarget::layer("Titled"), AnimatedProperty::ShadowOffset, points(&[(0.0, -10.0, 10.0, L), (8.0, 14.0, 10.0, EasingKind::SineInOut)])).unwrap();
```

Effects also combine: a glow with a shadow on one element, set after drawing
through `find_element_mut`.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/effects.rs
        let sun = session.draw_circle(x, y, 60.0, None, Some(Color::from_rgb(255, 210, 90)), true).unwrap();
        session.find_element_mut(sun).unwrap().set_effects(Some(DrawingEffects::glow(30.0, Color::from_rgb(255, 120, 40), 1.6).unwrap().with_shadow(PointF::new(14.0, 18.0), 14.0, Color::from_rgba(0, 0, 0, 200)).unwrap()));
```

### Keep a shadow's direction fixed while the element turns

**When you want this.** Objects spin under a light that stays put: the shadow
should always fall the same way. Or the opposite - a shadow painted on the
object that turns with it. `DrawingEffects::drop_shadow_with_direction` takes
a `ShadowDirection`.

**The shape.** `ShadowDirection::FixedInScene` keeps the shadow's direction
however the element turns (only the camera's roll turns it);
`ShadowDirection::RotatesWithElement` carries it round. The helper below makes
a card group, gives it the shadow, and binds its anchor and a full turn.
A plain `drop_shadow` behaves like `FixedInScene`: the dart that orients along
its path in "Move elements along a path and read the tangent back" keeps its
shadow below and to the right however it turns.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/effects_follow.rs
fn add_card(session: &mut DrawingSession, fonts: &FontRegistry, cx: f32, cy: f32, word: &str, color: Color, direction: ShadowDirection) {
    let mut card = DrawingGroup::new(None);
    card.add(fill_rect(cx - 110.0, cy - 70.0, 220.0, 140.0, Some(Color::from_rgb(250, 248, 244)), 16.0));
    card.add(fill_rect(cx - 110.0, cy - 70.0, 220.0, 34.0, Some(color), 16.0));
    card.add(fill_rect(cx - 110.0, cy - 50.0, 220.0, 14.0, Some(color), 0.0));
    card.add(TextShape::new(word, cx, cy + 34.0, 40.0, fonts, TextShapeOptions { color: Some(Color::from_rgb(40, 40, 60)), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap());
    let effects = DrawingEffects::drop_shadow_with_direction(PointF::new(22.0, 22.0), 10.0, Color::from_rgba(30, 24, 20, 150), direction).unwrap();
    let card = session.draw_shape(DrawingShape::from(card).with_effects(effects));
    let mut a = session.animations_mut();
    a.bind(card, AnimatedProperty::Anchor, points(&[(0.0, cx, cy, L)])).unwrap();
    a.bind(card, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (8.0, 360.0, L)])).unwrap();
}
```

**See also.** "Zoom and roll a camera while header layers stay still" in
BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md.

### Put bloom, vignette and tone curve on a layer as GPU passes, and animate a blur

**Also seen in.** draw_on.rs (a glow effect on one element), motion_path.rs (a drop
shadow on one element)

**When you want this.** A night scene should glow where it is lit, darken towards
the edges and get a filmic tone curve; or a panel should go in and out of focus.
These are whole-layer operations, and in real time they belong on the GPU.

**The shape.** `DrawingFrameOperations::NONE` is built up with `with_bloom(sigma,
gain)`, `with_vignette(FrameVignette { .. })` and `with_tone_curve(k, gain)` and
set on a layer with `set_frame_operations`. A blur is an EFFECT:
`DrawingEffects::blur(radius)` set on the layer with `set_effects`, replaced each
frame to animate it. Each panel is its own session so each can carry its own
operations, drawn into its box of the frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/light.rs
        let mut panels = Vec::new();
        for i in 0..4 {
            let mut panel = create_session(PW, PH, Color::BLACK, fonts);
            panel.add_layer("Night", Color::WHITE);
            let ops = match i {
                2 => DrawingFrameOperations::NONE.with_bloom(8.0, 0.9).unwrap(),
                3 => DrawingFrameOperations::NONE
                    .with_bloom(8.0, 0.9)
                    .unwrap()
                    .with_vignette(FrameVignette { center_x: PW as f32 / 2.0, center_y: PH as f32 * 0.48, radius_x: PW as f32 * 0.75, radius_y: PH as f32 * 0.62, strength: 0.38, minimum: 0.4 })
                    .unwrap()
                    .with_tone_curve(0.15, 1.08),
                _ => DrawingFrameOperations::NONE,
            };
            panel.get_layer_mut("Night").unwrap().set_frame_operations(Some(ops));
            panels.push(panel);
        }
```

Each frame every panel is repainted and drawn into its place; the second panel's
layer gets a blur whose size follows the time:

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/light.rs
        let sigma = (0.5 + 5.5 * ping_pong(seconds, 4.0)) as f32;
        // ...
        let places = [(LEFT_X, TOP_Y), (RIGHT_X, TOP_Y), (LEFT_X, BOTTOM_Y), (RIGHT_X, BOTTOM_Y)];
        for (i, (x, y)) in places.iter().enumerate() {
            self.paint_night(seconds, i);
            if i == 1 {
                self.panels[i].get_layer_mut("Night").unwrap().set_effects(Some(DrawingEffects::blur(sigma * 2.0).unwrap()));
            }
            self.panels[i].set_time(seconds);
            let target = part(&self.frame, *x, *y, PW as f32, PH as f32, width, height);
            self.panels[i].render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(target), ..Default::default() });
        }
```

**Watch for.**
- A blur RADIUS is twice the Gaussian's standard deviation (sigma); the scene
  passes `sigma * 2.0` for that reason.
- The frame operations work on the layer's straight sRGB colour (alpha left
  alone); vignette sizes are in calibrated units. The layer is drawn offscreen
  once, as for effects. On a layer that also has a glow, the bloom is not drawn.
- The bloom adds the blurred light; with 8-bit layers it cannot bloom as hard as
  float images on the CPU can.

**See also.** "Fill a picture per pixel on the CPU and let the GPU stretch it"
in BLUEPRINTS-Animation-PicturesAndSprites.md; "Give an element a shadow, a glow
or a blur and animate it"; the AGENT-README sections THE GPU VERSIONS and MASKS
AND EFFECTS.

### Transition between two layers on the GPU: dissolve, wipe, slide, push, fade through a colour

**When you want this.** One picture should hand over to another - a dissolve, a
soft or hard wipe, a slide, a push, or a dip to black - at a fraction you control
from the time, exact at both ends.

**The shape.** Both pictures are LAYERS of one session ("A" outgoing, "B"
incoming). Every frame `session.set_layer_transition("A", "B", transition,
fraction)` sets the transition at this frame's fraction; `clear_layer_transition`
ends it. One transition per session at a time, so the scene gives each of its six
panels a session of its own and draws each into its box of the frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transitions.rs
/// One opaque card on a layer of its own: a gradient, a ring and a big letter.
fn add_card(session: &mut DrawingSession, name: &str, letter: &str, top: Color, bottom: Color, ink: Color, fonts: &FontRegistry) {
    let gradient = LinearGradientFill::from_colors(PointF::new(0.0, 0.0), PointF::new(0.0, PANEL_HEIGHT as f32), top, bottom).unwrap();
    let card = session.add_layer(name, ink);
    card.add_shape(RectangleShape::with_fill(0.0, 0.0, PANEL_WIDTH as f32, PANEL_HEIGHT as f32, gradient.into(), 0.0).unwrap());
    card.add_shape(ring(110.0, 108.0, 64.0, 10.0, Some(ink)));
    card.add_shape(TextShape::new(letter, 270.0, 150.0, 120.0, fonts, TextShapeOptions { color: Some(ink), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap());
}

fn transitions() -> [(&'static str, DrawingTransition); 6] {
    [
        ("dissolve()", DrawingTransition::dissolve()),
        ("wipe(Right, softness 60)", DrawingTransition::wipe(DrawingTransitionDirection::Right, Some(60.0)).unwrap()),
        ("slide(Left)", DrawingTransition::slide(DrawingTransitionDirection::Left)),
        ("push(Up)", DrawingTransition::push(DrawingTransitionDirection::Up)),
        ("fade_through_color(Black)", DrawingTransition::fade_through_color(Color::BLACK)),
        ("wipe(Down) - hard edge", DrawingTransition::wipe(DrawingTransitionDirection::Down, None).unwrap()),
    ]
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transitions.rs
        let mut panels = Vec::new();
        for _ in 0..6 {
            let mut panel = create_session(PANEL_WIDTH, PANEL_HEIGHT, Color::BLACK, fonts);
            add_card(&mut panel, "A", "A", Color::from_rgb(240, 120, 60), Color::from_rgb(120, 30, 70), Color::from_rgb(255, 230, 160), fonts);
            add_card(&mut panel, "B", "B", Color::from_rgb(40, 150, 200), Color::from_rgb(20, 40, 100), Color::from_rgb(200, 255, 220), fonts);
            panels.push(panel);
        }
```

Each frame: a fraction from the time (with short holds at 0 and 1), then each
panel's transition set and the panel drawn:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transitions.rs
        // Short holds at 0 and 1.
        let fraction = (ping_pong(seconds, 4.0) * 1.25 - 0.125).clamp(0.0, 1.0) as f32;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transitions.rs
        for (i, (_, transition)) in transitions().into_iter().enumerate() {
            let panel = &mut self.panels[i];
            panel.set_time(seconds);
            panel.set_layer_transition("A", "B", transition, fraction).unwrap();
            let target = part(&self.frame, PANEL_X[i % 3], PANEL_Y[i / 3], PANEL_WIDTH as f32, PANEL_HEIGHT as f32, width, height);
            panel.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(target), ..Default::default() });
        }
```

The fraction comes from a small ping-pong helper (0 to 1 and back over twice the
period):

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/transitions.rs
fn ping_pong(seconds: f64, period: f64) -> f64 {
    let t = (seconds / period).rem_euclid(2.0);
    if t <= 1.0 {
        t
    } else {
        2.0 - t
    }
}
```

**Watch for.**
- Exact for OPAQUE layers: a translucent incoming layer is composited over the
  outgoing one rather than mixed with it.
- Slides and pushes move the layers by whole device pixels inside the session's
  frame.
- The incoming layer is drawn over the outgoing one whichever is listed higher;
  layers listed above both stay on top.
- `wipe` with `None` softness is a hard edge; `wipe` returns a `Result` (a bad
  softness is refused), the others do not.

**See also.** "Fade a whole composition, or one layer, and draw it with or
without its background" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; the
AGENT-README section THE GPU VERSIONS.

## Noise, particles and motion blur

### Draw evolving noise on the GPU with NoiseShape

**When you want this.** Clouds, grain, terrain, the light net on a pool floor:
noise that evolves over time, computed per pixel on the GPU so a full panel costs
nothing on the CPU.

**The shape.** `NoiseShape::new(x, y, width, height, kind, seed, frequency,
NoiseShapeOptions { fill, stops })` draws a rectangle of noise. `fill` is a
`DrawingNoiseFillOptions` (z, octaves, lacunarity, gain, offset); passing the
time (times a speed) as `z` makes it evolve. `stops` maps the value (-1 at
position 0, 1 at position 1) through colours. The kinds are `Value`, `Gradient`
and `Caustics`; more octaves make a fractal.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/noise.rs
        let fill = |z: f64| DrawingNoiseFillOptions { z: Some(z), ..DrawingNoiseFillOptions::default() };
        // The panels sample the noise at their drawing position: the gradient and fractal panels
        // shift it so that they sample from GRADIENT_NOISE_X and TERRAIN_NOISE_X (x 448 and x 864),
        // whatever their own x.
        let cool_fill = DrawingNoiseFillOptions { offset_x: (GRADIENT_NOISE_X - PANEL_X[1]) as f64, ..fill(seconds) };
        let warm = NoiseShapeOptions { fill: fill(seconds), stops: stops(&[(0.0, Color::BLACK), (1.0, Color::from_rgb(255, 217, 153))]) };
        let cool = NoiseShapeOptions { fill: cool_fill, stops: stops(&[(0.0, Color::BLACK), (1.0, Color::from_rgb(153, 217, 255))]) };
        // The caustics panel (its stops: dark blue, pale blue, white).
        let s = &self.settings;
        let water = NoiseShapeOptions {
            fill: DrawingNoiseFillOptions { z: Some(seconds * s.get("speed") as f64), octaves: s.get("octaves") as u32, lacunarity: 1.7, gain: 0.6, ..DrawingNoiseFillOptions::default() },
            stops: stops(&[(0.0, Color::from_rgb(10, 40, 90)), (0.75, Color::from_rgb(110, 180, 220)), (1.0, Color::WHITE)]),
        };
        let land = NoiseShapeOptions { fill: DrawingNoiseFillOptions { z: Some(seconds * 0.4), octaves: 5, offset_x: seconds * 6.0 + (TERRAIN_NOISE_X - PANEL_X[3]) as f64, ..DrawingNoiseFillOptions::default() }, stops: self.terrain.clone() };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/noise.rs
        let noise = self.session.get_layer_mut("Noise").unwrap();
        noise.clear();
        noise.add_shape(NoiseShape::new(PANEL_X[0], PANEL_Y, PANEL, PANEL_HEIGHT, DrawingNoiseKind::Value, 11, 0.025, warm).unwrap());
        noise.add_shape(NoiseShape::new(PANEL_X[1], PANEL_Y, PANEL, PANEL_HEIGHT, DrawingNoiseKind::Gradient, 11, 0.025, cool).unwrap());
        noise.add_shape(NoiseShape::new(PANEL_X[2], PANEL_Y, PANEL, PANEL_HEIGHT, DrawingNoiseKind::Caustics, 7, s.get("frequency"), water).unwrap());
        noise.add_shape(NoiseShape::new(PANEL_X[3], PANEL_Y, PANEL, PANEL_HEIGHT, DrawingNoiseKind::Gradient, 5, 0.006, land).unwrap());
```

The caustics panel's frequency, speed and octaves are scene controls, so they can
be tuned on the page while the scene plays:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/noise.rs
const CONTROLS: &[Control] = &[
    Control::Slider { key: "frequency", label: "Caustics frequency (per unit)", min: 0.01, max: 0.05, step: 0.001, default: 0.02 },
    Control::Slider { key: "speed", label: "Caustics speed (z per second)", min: 0.1, max: 1.0, step: 0.05, default: 0.3 },
    Control::Choice { key: "octaves", label: "Caustics octaves", options: &[("1", 1.0), ("2", 2.0), ("3", 3.0)], default: 2.0 },
];
```

**Watch for.**
- The noise is sampled at the shape's drawing position: moving a panel moves it
  over a different part of the pattern. `offset_x` shifts the pattern, which is
  how the sample keeps a panel showing a chosen part of it wherever the panel
  stands.
- For the Value and Gradient kinds, the GPU's pattern for a seed is NOT the CPU's
  (`DrawingNoise::fill`); the Caustics kind is the same on both within float
  rounding. Anything POSITIONED by noise or `DrawingRandom` on the CPU lands
  exactly where the exact arithmetic puts it.
- Two stops at one position make a hard threshold.
- The `DrawingNoiseKind` enum gains variants over time; give an exhaustive
  `match` on it a catch-all arm.

**See also.** "Place things with a seeded DrawingRandom and fill exact noise on
the CPU"; "Write a scene as a DemoScene that records into a VectorScene at a
given time" in BLUEPRINTS-Animation-SessionsLayersAndTime.md (controls and
read-outs); the AGENT-README sections PIXEL PLANES and THE GPU VERSIONS.

### Place things with a seeded DrawingRandom and fill exact noise on the CPU

**Also seen in.** light.rs (lit windows), camera.rs (a star field)

**When you want this.** Scattered things - stars, lit windows, dots - should land
in the same places on every run and at every seek, and a small panel needs noise
values that are exactly reproducible.

**The shape.** `DrawingRandom::new(seed)` is a seeded stream:
`next_int_between`, `next_double`, `uniform(low, high)` and `normal(mean,
deviation)`. Making a new stream with the same seed inside `render` replays the
same sequence every frame, so drawing more of it as time passes adds dots without
moving the earlier ones. `DrawingNoise::fill` writes exact noise into a
`DrawingPlane`; plane arithmetic (`multiply`, `add`) maps it to 0..1, and a
`DrawingPlaneImage` turns the values into a picture.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/noise.rs
        // The dots: one seeded stream; more appear as the scene plays, and they never move.
        let dots = self.session.get_layer_mut("Dots").unwrap();
        dots.clear();
        dots.add_shape(fill_rect(32.0, DOTS_Y, DOTS_WIDTH, DOTS_HEIGHT, Some(Color::from_rgb(13, 15, 26)), 0.0));
        let mut random = DrawingRandom::new(7);
        let count = (40.0 + seconds * 45.0) as i32;
        for _ in 0..count {
            let x = random.next_int_between(4, DOTS_WIDTH as i32 - 8).unwrap() as f32;
            let normal = random.normal(0.5, 0.15).clamp(0.0, 1.0);
            let uniform = random.next_double();
            dots.add_shape(fill_rect(32.0 + x, DOTS_Y + (normal * 60.0) as i32 as f32 + 4.0, 4.0, 4.0, Some(ACCENT), 0.0));
            dots.add_shape(fill_rect(32.0 + x, DOTS_Y + 80.0 + (uniform * 60.0) as i32 as f32, 4.0, 4.0, Some(Color::from_rgb(120, 190, 255)), 0.0));
        }
```

The exact CPU fill of a small plane, shown stretched:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/noise.rs
        let scale = 284.0 / CPU_W as f64;
        DrawingNoise::fill(&mut self.plane, DrawingNoiseKind::Gradient, 11, 0.025 * scale, DrawingNoiseFillOptions { z: Some(seconds), ..DrawingNoiseFillOptions::default() }).unwrap();
        let mut cpu = self.plane.clone();
        cpu.multiply(0.5).add(0.5);
        let mut image = DrawingPlaneImage::new(CPU_W, CPU_H).unwrap();
        let values = cpu.data().to_vec();
        image.fill_with(|x, y| {
            let v = values[(y * CPU_W + x) as usize];
            [v * 0.6, v * 0.85, v, 1.0]
        });
        let picture = ImageSource::from_plane_image(&image).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/noise.rs
        self.session.set_active_layer("Noise");
        self.session.draw_image(&picture, RectangleF::new(956.0, DOTS_Y, 284.0, DOTS_HEIGHT), ImageSampling::Linear).unwrap();
```

Random values drawn once in a constructor and kept, for things that twinkle with
time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/light.rs
        let mut random = DrawingRandom::new(2026);
        let windows = (0..WINDOWS)
            .map(|_| {
                let x = random.next_int_between(20, PW as i32 - 30).unwrap() as f32;
                let y = random.next_int_between(130, PH as i32 - 20).unwrap() as f32;
                let w = random.next_int_between(5, 11).unwrap() as f32;
                let h = random.next_int_between(6, 13).unwrap() as f32;
                (x, y, w, h, random.next_double())
            })
            .collect();
```

**Watch for.**
- `DrawingNoise::fill` is the slow route kept for exact pixels: a full
  1280 x 720 fill takes a frame or more on one thread. Fill a small plane.
- Never seed from a clock: the same seed and the same calls give the same values,
  which is what makes a seek show what playing shows.

**See also.** "Draw evolving noise on the GPU with NoiseShape"; "Fill a picture
per pixel on the CPU and let the GPU stretch it" in
BLUEPRINTS-Animation-PicturesAndSprites.md; the AGENT-README section PIXEL
PLANES (NOISE AND RANDOMNESS).

### Draw particle systems as pure functions of the time

**When you want this.** Fountains, firework bursts, snow: thousands of small
soft dots that must play the same at every seek and pause with the clock.

**The shape.** A `DrawingParticleSystem::new(seed)` is DATA: a seed and its
emitters, added with `add_emitter(DrawingParticleEmitter::new())` and configured
through setters (position, rate or burst, start time, lifetime and variation,
direction and spread in degrees, speed, gravity, drift, spawn radius, start and
end size, opacity and colour). Each frame `session.draw_particles(&system,
seconds, softness)` draws the particles of THAT time as one instanced GPU draw of
discs on the active layer; softness 0 is solid, 1 a radial fade.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/particles.rs
        let mut fountain = DrawingParticleSystem::new(1);
        {
            let e = fountain.add_emitter(DrawingParticleEmitter::new());
            e.set_x(250.0);
            e.set_y(640.0);
            e.set_rate(90.0).unwrap();
            e.set_lifetime(2.2).unwrap();
            e.set_lifetime_variation(0.6).unwrap();
            e.set_direction(-90.0);
            e.set_spread(26.0);
            e.set_speed(330.0);
            e.set_speed_variation(60.0).unwrap();
            e.set_gravity_y(260.0);
            e.set_start_size(12.0);
            e.set_end_size(4.0);
            e.set_size_variation(0.3).unwrap();
            e.set_start_opacity(1.0);
            e.set_end_opacity(0.0);
            e.set_start_color(Color::from_rgb(140, 220, 255));
            e.set_end_color(Color::from_rgb(40, 90, 255));
        }
```

Bursts at staggered start times (one emitter per burst):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/particles.rs
        let mut fireworks = DrawingParticleSystem::new(2);
        for i in 0..6u32 {
            let e = fireworks.add_emitter(DrawingParticleEmitter::new());
            e.set_x(560.0 + ((i * 137) % 420) as f32);
            e.set_y(200.0 + ((i * 71) % 160) as f32);
            e.set_burst(110);
            e.set_start_time(0.3 + i as f64 * 1.25).unwrap();
```

Snow that is already falling when the scene starts - its emitter started six
seconds before time 0:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/particles.rs
            let e = snow.add_emitter(DrawingParticleEmitter::new());
            e.set_x(1130.0);
            e.set_y(40.0);
            e.set_spawn_radius(110.0).unwrap();
            e.set_rate(35.0).unwrap();
            e.set_start_time(-6.0).unwrap();
            e.set_lifetime(7.0).unwrap();
```

Drawing them, and counting the live ones for a read-out:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/particles.rs
        self.session.set_time(seconds);
        self.session.get_layer_mut("Particles").unwrap().clear();
        self.session.set_active_layer("Particles");
        self.session.draw_particles(&self.fountain, seconds, None).unwrap();
        self.session.draw_particles(&self.fireworks, seconds, Some(0.6)).unwrap();
        self.session.draw_particles(&self.snow, seconds, Some(0.0)).unwrap();
        let count = |s: &DrawingParticleSystem| s.get_particles(seconds).map(|p| p.len()).unwrap_or(0);
```

Particles fly up past the content's top, so the header is added LAST, over an
opaque band:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/particles.rs
        // The header goes on last, over an opaque band: particles fly up past the content's top.
        let mut session = create_session(FRAME_WIDTH, FRAME_HEIGHT, BACKDROP, fonts);
        let sky = LinearGradientFill::from_colors(PointF::new(0.0, CONTENT_TOP), PointF::new(0.0, FRAME_HEIGHT as f32), Color::from_rgb(8, 10, 26), Color::from_rgb(30, 26, 52)).unwrap();
        session.add_layer("Sky", BACKDROP).add_shape(RectangleShape::with_fill(0.0, CONTENT_TOP, FRAME_WIDTH as f32, FRAME_HEIGHT as f32 - CONTENT_TOP, sky.into(), 0.0).unwrap());
        session.add_layer("Particles", INK);
        session.add_layer("Notes", DIM);
        add_header(&mut session, TITLE, DESCRIPTION, true);
```

**Watch for.**
- Setters that can be given a bad value (a negative rate or lifetime, a
  variation out of range) return a `Result`; the others do not.
- Later particles are drawn over earlier ones.
- `draw_particles` adds to the session's ACTIVE layer: set it first, and clear
  the layer each frame, since every call adds a new shape.

**See also.** "Give each scene a header with a shared frame session" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; the AGENT-README sections PIXEL
PLANES (PARTICLES) and THE GPU VERSIONS.

### Average sub-frames for motion blur on the GPU through the VectorScene

**When you want this.** Fast motion - a swinging ball, a spinning bar - should
streak like film, by averaging many renders of the drawing at times spread across
the shutter, and the streak should fade correctly into transparency.

**The shape.** `DrawingMotionBlur::get_sample_times(t, frame_duration, samples,
shutter)` gives the sub-frame times. The scene works one level below sessions,
on the frame's `VectorScene`: it pushes one group for the whole average, and for
each sample time it rebuilds the drawing at that moment, pushes a group with the
blend mode `Compose::Plus` at `1 / samples` opacity, renders the session into it
and pops. The renderer composites the sums on the GPU.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_blur.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        let targets: Vec<SessionRenderOptions> = PANEL_X.iter().map(|x| SessionRenderOptions { include_background: false, target: Some(part(&self.frame, *x, PANEL_Y, PANEL, PANEL, width, height)), ..Default::default() }).collect();
        self.moment(seconds);
        let sharp = &targets[0];
        self.drawing.render_with(scene, width, height, sharp);
        let times = DrawingMotionBlur::get_sample_times(seconds, FRAME_DURATION, SAMPLES, Some(1.0)).unwrap();
        let plus = BlendMode::new(Mix::Normal, Compose::Plus);
        for target in [&targets[1], &targets[2]] {
            // The groups cover only the panel: a compose other than source-over composites its
            // whole shape, so a canvas-sized shape would cost a canvas-sized pass per sample.
            let r = target.target.unwrap();
            let canvas = Rect::new(r.x as f64, r.y as f64, (r.x + r.width) as f64, (r.y + r.height) as f64);
            // One group holds the average (kept offscreen by the renderer because it holds groups
            // of another compose mode): each sample adds 1/16 of itself.
            scene.push_layer(BlendMode::default(), 1.0, Affine::IDENTITY, &canvas);
            for t in &times {
                self.moment(*t);
                scene.push_layer(plus, 1.0 / SAMPLES as f32, Affine::IDENTITY, &canvas);
                self.drawing.render_with(scene, width, height, target);
                scene.pop_layer();
            }
            scene.pop_layer();
        }
    }
```

The drawing is rebuilt for any moment by one method, which is what makes the
sub-frames possible:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_blur.rs
    /// The drawing at one moment: a ball swinging from side to side and a bar spinning.
    fn moment(&mut self, time: f64) {
        let moving = self.drawing.get_layer_mut("Moving").unwrap();
        moving.clear();
        let ball_x = (192.0 + 140.0 * (time * 5.0).sin()) as f32;
        moving.add_shape(disc(ball_x, 96.0, 30.0, Some(ACCENT)));
        let angle = time * 9.0;
        let (dx, dy) = ((120.0 * angle.cos()) as f32, (120.0 * angle.sin()) as f32);
        moving.add_shape(PolylineShape::new(&[PointF::new(192.0 - dx, 250.0 - dy), PointF::new(192.0 + dx, 250.0 + dy)], PolylineShapeOptions { stroke_thickness: 18.0, color: Some(Color::from_rgb(120, 200, 255)), ..PolylineShapeOptions::default() }).unwrap());
        self.drawing.set_time(time);
    }
```

`BlendMode`, `Compose`, `Mix`, `Affine` and `Rect` come from the crate's
re-exports:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/motion_blur.rs
use codebrix_webgpu_animation::kurbo::{Affine, Rect};
use codebrix_webgpu_animation::peniko::{BlendMode, Compose, Mix};
use codebrix_webgpu_animation::planes::DrawingMotionBlur;
```

**Watch for.**
- Size every pushed group to the panel, not the canvas: a compose mode other
  than source-over composites its whole shape, so a canvas-sized clip costs a
  canvas-sized pass per sample.
- The sums happen in the 8-bit target, so the average is a little coarser than
  an exact integer average; for exact averages of pixels the application already
  has, the CPU `DrawingFrameAccumulator` stays available.
- Each sample renders the drawing again: the cost grows with the sample count.

**See also.** the AGENT-README sections THE LOW-LEVEL DOOR: VectorScene and
PIXEL PLANES (MOTION BLUR).

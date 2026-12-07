# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: text on paths, formations and combined motion

These recipes move things along paths and into shapes. Text is drawn on by
tracing its glyph outlines, set along a curve and slid, or sent along a route
as a train of letters that settles exactly where the text block would draw
it; a wheel rolls over hills, tipping with the slope and turning with the
distance covered. Formations fill a shape with many small objects that arrive
on a schedule - dots spiralling in to form a word, leaves falling in a breeze
and heaping up from the ground - every one a function of the time, so
seeking works.

The rest combine and query. Combining bindings add or multiply one motion on
top of another, and a transform anchor makes an element scale or turn about
its own centre. Paths answer questions about points - inside or not, how far
from the edge, the nearest edge point, the gap to another area moved by an
offset - and layers switch on and off at exact times through bool tracks, or
serve only as a matte for another layer. Reach for this file when motion is
more than one property moving between keys.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw text on by tracing its outlines, then fill it](#draw-text-on-by-tracing-its-outlines-then-fill-it)
- [Set a line of text along a path and slide it](#set-a-line-of-text-along-a-path-and-slide-it)
- [Send text along a path as a train of letters that settles in place](#send-text-along-a-path-as-a-train-of-letters-that-settles-in-place)
- [Roll a wheel over hills along a path](#roll-a-wheel-over-hills-along-a-path)
- [Fill a shape with dots that spiral in on a schedule](#fill-a-shape-with-dots-that-spiral-in-on-a-schedule)
- [Heap leaves up from the ground with a swaying fall in a breeze](#heap-leaves-up-from-the-ground-with-a-swaying-fall-in-a-breeze)
- [Add and multiply motions with combining bindings](#add-and-multiply-motions-with-combining-bindings)
- [Scale or rotate about a chosen point with a transform anchor](#scale-or-rotate-about-a-chosen-point-with-a-transform-anchor)
- [Ask a path about points: inside, edge distance, nearest point](#ask-a-path-about-points-inside-edge-distance-nearest-point)
- [Measure the gap between two areas, one of them moved by an offset](#measure-the-gap-between-two-areas-one-of-them-moved-by-an-offset)
- [Switch layers on and off with bool tracks](#switch-layers-on-and-off-with-bool-tracks)
- [Mask with a matte layer that stays hidden](#mask-with-a-matte-layer-that-stays-hidden)

## Related blueprints

- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - drawing paths on, moving along a path and combining paths as areas
- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - laying out, revealing and staggering text in place
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - tracks, bindings and time windows these recipes build on
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - masks and the camera
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Text drawn on and set along paths

### Draw text on by tracing its outlines, then fill it

**When you want this.** Text appears as if written: every contour is traced,
then the fill fades in. A layout's `get_outline_at(x, y)` gives the glyph
outlines as one path; a `PathShape` of it with `TrimEnd` bound from 0 to 1
traces them, and a separate text block fades in with an opacity track.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/outlined_text.rs
        // Draw-on: the outlines are paths, so the trim writes them out.
        let draw_on = session.layout_text("Draw on, then fill", 92.0, None, None).unwrap();
        let mut strokes = PathShape::with_style(draw_on.get_outline_at(40.0, 304.0), style(2.0), Some(Color::from_rgb(140, 200, 255)), None, None);
        strokes.set_trim_end(0.0).unwrap();
        let strokes = session.draw_path(strokes);
        session.animations_mut().bind(strokes, AnimatedProperty::TrimEnd, floats(&[(0.3, 0.0, L), (3.8, 1.0, EasingKind::SineInOut)])).unwrap();
        let block = DrawingShape::from(TextBlockShape::new(draw_on, 40.0, 304.0, Some(Color::from_rgb(140, 200, 255))).unwrap()).with_opacity(0.0);
        let block = session.draw_shape(block);
        session.animations_mut().bind(block, AnimatedProperty::Opacity, floats(&[(3.6, 0.0, L), (4.6, 1.0, EasingKind::CubicOut)])).unwrap();
```

**Watch for.** A `PathShape` starts with `TrimEnd` at 1 (the whole path).
Before a bound track's first key the track holds its first value, so once
`set_time` runs (the scene's `render` calls it every frame) the outlines show
nothing until 0.3 seconds. The `set_trim_end(0.0)` call only matters if the
session is drawn before any `set_time`.

### Set a line of text along a path and slide it

**When you want this.** Letters ride a curve, each turned to the path's
direction, and travel along it. `layout.get_outline_along_path(&path,
start_distance, offset)` places each cluster on the path; an `AnimatedShape`
recomputes it with a moving start distance.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/outlined_text.rs
        // Text on a path, sliding along it.
        let wave = PathGeometry::parse(WAVE).unwrap();
        session.draw_path(PathShape::with_style(wave.clone(), style(1.5), Some(Color::from_rgba(132, 138, 164, 90)), None, None));
        let along = session.layout_text("letters ride the curve, each one turned to follow it", 30.0, None, None).unwrap();
        let travel = wave.get_length() - along.width() - 20.0;
        let along_fill = LinearGradientFill::from_colors(PointF::new(40.0, 0.0), PointF::new(1240.0, 0.0), Color::from_rgb(140, 230, 160), Color::from_rgb(255, 176, 72)).unwrap();
        session.draw_shape(AnimatedShape::new(
            move |t| {
                let outline = along.get_outline_along_path(&wave, 10.0 + (ping_pong(t, 8.0) as f32 * travel), -6.0).ok()?;
                Some(PathShape::with_fill(outline, along_fill.clone().into()).into())
            },
            0.0,
        ));
```

**See also.** "Send text along a path as a train of letters that settles in
place" for pieces that travel and settle; AGENT-README "TEXT BLOCKS, REVEALS,
STAGGERS, CAPTIONS, TEXT ALONG A PATH".

### Send text along a path as a train of letters that settles in place

**When you want this.** The letters of a word roll in along a route one after
another and end exactly where the text block would draw them, upright, with a
small overshoot that settles.

**The shape.** Lay the word out where it should end; the route ends at the
block's centre heading right. `bind_text_along_path(&block, TextUnit::Character,
"Letters", &route, progress, PathTrainOptions {...})` adds the pieces to the
named layer and sends them as a train: order, stagger, spacing that closes as
they arrive (`spacing_scale` as a float track), `roll_on_baseline`, and
`extend_beyond_ends` so a progress past 1 overshoots straight on and eases
back.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/rolling_text.rs
        // The word, laid out where it should end up; a ghost of it marks the resting places.
        let layout = session.layout_text(WORD, 120.0, None, None).unwrap();
        let (left, top) = ((FRAME_WIDTH as f32 - layout.width()) / 2.0, 130.0);
        session.draw_shape(TextBlockShape::new(layout.clone(), left, top, Some(Color::from_rgba(132, 138, 164, 40))).unwrap());
        let (cx, cy) = (left + layout.width() / 2.0, top + layout.height() / 2.0);
        // The route: from off the left edge, a swoop down and up, ending heading right (so the letters arrive upright).
        let p = PointF::new;
        let route = PathGeometryBuilder::new()
            .move_to(cx - 1150.0, cy + 40.0)
            .cubic_to(p(cx - 900.0, cy + 190.0), p(cx - 700.0, cy - 120.0), p(cx - 460.0, cy + 20.0))
            .cubic_to(p(cx - 280.0, cy + 120.0), p(cx - 160.0, cy), p(cx, cy))
            .build();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/rolling_text.rs
        let progress = floats(&[(0.3, 0.0, L), (3.6, 1.025, EasingKind::SineOut), (4.6, 1.0, EasingKind::SineInOut)]);
        let block = TextBlockShape::new(layout, left, top, Some(ACCENT)).unwrap();
        session.add_layer("Letters", ACCENT);
        let options = PathTrainOptions {
            order: StaggerOrder::Reverse,
            stagger: 0.07,
            spacing: 80.0,
            spacing_scale: Some(floats(&[(0.0, 1.0, L), (2.6, 1.0, L), (4.8, 0.0, EasingKind::SineInOut)])),
            roll_on_baseline: true,
            extend_beyond_ends: true,
            ..PathTrainOptions::default()
        };
        session.animations_mut().bind_text_along_path(&block, TextUnit::Character, "Letters", &route, progress, options).unwrap();
```

**Watch for.** White-space pieces are left out of the train. The layer named
must exist before the call.

**See also.** AGENT-README "ROLLING AND TRAINS ALONG PATHS" and "TEXT BLOCKS,
REVEALS, STAGGERS, CAPTIONS, TEXT ALONG A PATH".

### Roll a wheel over hills along a path

**When you want this.** An object travels along a path, tipping with the
slope and turning like a wheel with the distance covered.
`bind_along_path(id, &path, progress, PathTravelOptions { orient_to_path,
roll_radius, upright_at_progress, .. })` does both; the roll adds to the
facing rotation.

**The shape.** The wheel is a group drawn round its hub at (0, 0), added to a
layer with `add_element`. The path is the hub's path; the ground is drawn one
radius below it, square to the path, from `get_point_at` (position and
tangent). The read-out reads the element's current rotation back through
`find_element(id).transform().rotation()` and splits it into heading and
roll.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/rolling_text.rs
        // The hills: the path of the wheel's hub; the ground lies one radius below it, square to the path.
        let hills = PathGeometryBuilder::new()
            .move_to(40.0, 560.0)
            .cubic_to(p(190.0, 560.0), p(250.0, 470.0), p(380.0, 480.0))
            .cubic_to(p(500.0, 490.0), p(540.0, 610.0), p(680.0, 610.0))
            .cubic_to(p(820.0, 610.0), p(860.0, 500.0), p(980.0, 505.0))
            .cubic_to(p(1090.0, 510.0), p(1140.0, 580.0), p(1240.0, 580.0))
            .build();
        let mut ground: Vec<PointF> = (0..=300).map(|i| {
            let q = hills.get_point_at(i as f32 / 300.0);
            p(q.position.x - q.tangent.y * WHEEL_RADIUS, q.position.y + q.tangent.x * WHEEL_RADIUS)
        }).collect();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/rolling_text.rs
        // The wheel, drawn round its hub at (0, 0): a rim, spokes and one red spoke to follow.
        let mut wheel = DrawingGroup::new(None);
        wheel.add(CircleShape::new(0.0, 0.0, WHEEL_RADIUS - 2.0, ShapeOptions { stroke_thickness: 4.0, color: Some(INK), is_filled: false }).unwrap());
        for i in 0..6 {
            let a = i as f64 * std::f64::consts::PI / 3.0;
            wheel.add(line(0.0, 0.0, (WHEEL_RADIUS as f64 * a.cos()) as f32, (WHEEL_RADIUS as f64 * a.sin()) as f32, 2.0, Some(DIM)));
        }
        wheel.add(line(0.0, 0.0, 0.0, -(WHEEL_RADIUS - 3.0), 4.0, Some(Color::from_rgb(240, 84, 110))));
        wheel.add(disc(0.0, 0.0, 5.0, Some(ACCENT)));
        let wheel = session.add_layer("Riders", INK).add_element(wheel);
        let wheel_progress = floats(&[(0.4, 0.0, L), (7.4, 1.0, EasingKind::SineInOut)]);
        session.animations_mut().bind_along_path(wheel, &hills, wheel_progress.clone(), PathTravelOptions { orient_to_path: true, roll_radius: WHEEL_RADIUS, upright_at_progress: UPRIGHT, ..PathTravelOptions::default() }).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/rolling_text.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        // The wheel's rotation is its heading plus its roll (distance from where it is upright / radius).
        let point = self.hills.get_point_at(self.wheel_progress.evaluate(seconds).unwrap_or(0.0));
        let roll = (point.distance - UPRIGHT * self.hills.get_length()) as f64 / WHEEL_RADIUS as f64 * 180.0 / std::f64::consts::PI;
        let rotation = self.session.find_element(self.wheel).map_or(0.0, |w| w.transform().rotation());
        let readout = format!("wheel rotation {rotation:>7.1} deg  =  heading {:>6.1} deg  +  roll {roll:>7.1} deg  (distance / radius)", point.angle());
        let fonts = self.fonts.clone();
        let now = self.session.get_layer_mut("Now").unwrap();
        now.clear();
        now.add_shape(TextShape::new(&readout, 40.0, 700.0, 15.0, &fonts, TextShapeOptions { color: Some(INK), ..TextShapeOptions::default() }).unwrap());
        self.session.render_with_background(scene, width, height);
```

**Watch for.** Build `PathTravelOptions` with `..PathTravelOptions::default()`:
`upright_at_progress` defaults to 1, not 0.

**See also.** "Move elements along a path and read the tangent back" in
BLUEPRINTS-Animation-FillsPathsAndEffects.md; AGENT-README "ROLLING AND
TRAINS ALONG PATHS".

## Formations

### Fill a shape with dots that spiral in on a schedule

**When you want this.** Many small objects arrive over time to form a shape
- a word made of dots that spiral in from the centre outwards, many in the
middle of the arrivals and few at the ends. Everything is a function of the
time, so seeking works.

**The shape.** The target shape is a text layout's glyph outline
(`get_outline_at`). `FormationTargets::fill_geometry` covers it with jittered
spots ranked by an arrival order (`CenterOutArrivalOrder`).
`ArrivalSchedule::new(first, last, profile).get_times(n)` gives each spot its
arrival time. `FormationMember::from_targets` asks a closure for each spot's
way in (a `SpiralArrival` with seeded radius and angle from
`DrawingRandom::for_key`). `bind_formation(&members, "Resting", "Travelling",
resting_shape, Some(&mut travelling_shapes))` puts resting dots on the first
layer, shown from their arrival, and travellers on the second, posed by one
binding.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/formation_spiral.rs
        let layout = session.layout_text(WORD, 300.0, None, None).unwrap();
        let left = (FRAME_WIDTH as f32 - layout.width()) / 2.0;
        let outline = layout.get_outline_at(left, 150.0);
        session.draw_shape(PathShape::new(outline.clone(), ShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 60)), is_filled: false }).unwrap());
        let targets = FormationTargets::fill_geometry(&outline, FormationTargetOptions { spacing: 7.5, jitter: 0.25, edge_clearance: 2.5, seed: SEED, order: Some(Box::new(CenterOutArrivalOrder::new(false))) }).unwrap();
        let profile = ArrivalRateProfile::default();
        let times = ArrivalSchedule::new(FIRST_ARRIVAL, LAST_ARRIVAL, Some(profile.clone())).unwrap().get_times(targets.len());
        let members = FormationMember::from_targets(&targets, &times, |target, arrival, k| {
            let mut random = DrawingRandom::for_key(SEED, k as i64);
            let travel = random.uniform(1.2, 1.7);
            // ...
            let start_radius = random.uniform(240.0, 460.0) as f32;
            let options = SpiralArrivalOptions { start_angle: random.uniform(0.0, 360.0) as f32, turns: 1.25, start_scale: 1.8, ..SpiralArrivalOptions::default() };
            let path: Rc<dyn IArrivalPath> = Rc::new(SpiralArrival::new(FormationPose::at(target.position.x, target.position.y), arrival - travel, arrival, start_radius, options).unwrap());
            path
        })
        .unwrap();
        session.add_layer("Resting", ACCENT);
        session.add_layer("Travelling", ACCENT);
        let spots: Vec<PointF> = targets.iter().map(|t| t.position).collect();
        let mut travelling = |k: usize| vec![DrawingShape::from(disc(0.0, 0.0, RADIUS, Some(color_of(k))))];
        let formation = session.animations_mut().bind_formation(&members, "Resting", "Travelling", |k| DrawingShape::from(disc(spots[k].x, spots[k].y, RADIUS, Some(color_of(k)))), Some(&mut travelling)).unwrap();
```

The colour of a dot, the same on every run, from a keyed random:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/formation_spiral.rs
fn color_of(k: usize) -> Color {
    PALETTE[DrawingRandom::for_key(SEED + 1, k as i64).next_int(PALETTE.len() as i32).unwrap_or(0) as usize]
}
```

A read-out from the bound formation:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/formation_spiral.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        let arrived = self.times.iter().take_while(|t| **t <= seconds).count();
        let readout = format!("spots {}    resting {}    spiralling in {}", self.formation.count(), arrived, self.formation.get_travelling_count(seconds));
        let fonts = self.fonts.clone();
        let now = self.session.get_layer_mut("Now").unwrap();
        now.clear();
        now.add_shape(LineShape::new(graph_x(seconds), GRAPH.2 - 4.0, graph_x(seconds), GRAPH.3, LineShapeOptions { stroke_thickness: 2.0, color: Some(INK) }).unwrap());
        now.add_shape(TextShape::new(&readout, 1248.0, 46.0, 16.0, &fonts, TextShapeOptions { color: Some(ACCENT), align: TextAlign::Right, ..TextShapeOptions::default() }).unwrap());
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.**
- Travelling shapes are drawn at the origin (`disc(0.0, 0.0, ...)`): the
  binding poses them. Resting shapes are drawn at their spot.
- The header is added after the formation layers, with an opaque band, so the
  dots fly behind it.

**See also.** AGENT-README "FORMATIONS".

### Heap leaves up from the ground with a swaying fall in a breeze

**When you want this.** Objects fall into a shape and pile up from the bottom
- leaves drifting down in a breeze and settling into a heart and an arch.
`HeapArrivalOrder::new(ground_y)` ranks spots bottom-up;
`SwayingFallArrival` drifts each one down with sway, rock and flutter, carried
by an air function of the time, into a seeded resting pose.

**The shape.** The target is a combined path (a heart built with
`PathGeometryBuilder` cubics, united with an arch that is itself a rounded
rectangle minus another). Each member's resting pose (`FormationPose::new`
with rotation and scale) is stored as it is made so the resting shapes can be
given the same pose through `to_transform()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/formation_heap.rs
/// How far the air has moved sideways by a time: a steady breeze that gusts a little.
fn breeze(seconds: f64) -> f64 {
    14.0 * seconds + 10.0 * (0.7 * seconds).sin()
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/formation_heap.rs
        let arch = PathGeometry::rounded_rectangle(RectangleF::new(680.0, 280.0, 480.0, GROUND - 280.0), 36.0).subtract(&PathGeometry::rounded_rectangle(RectangleF::new(790.0, 390.0, 260.0, 300.0), 130.0), None).unwrap();
        let shape = heart.union(&arch, None).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/formation_heap.rs
        let targets = FormationTargets::fill_geometry(&shape, FormationTargetOptions { spacing: 12.0, jitter: 0.3, edge_clearance: 4.0, seed: SEED, order: Some(Box::new(HeapArrivalOrder::new(GROUND).unwrap())) }).unwrap();
        let times = ArrivalSchedule::new(3.0, 7.4, None).unwrap().get_times(targets.len());
        let leaf = PathGeometry::parse("M -10 0 C -5 -7 5 -7 10 0 C 5 7 -5 7 -10 0 Z").unwrap();
        let rests = Rc::new(RefCell::new(vec![FormationPose::at(0.0, 0.0); targets.len()]));
        let air: Rc<dyn Fn(f64) -> f64> = Rc::new(breeze);
        let members = FormationMember::from_targets(&targets, &times, |target, arrival, k| {
            let mut random = DrawingRandom::for_key(SEED, k as i64);
            let rotation = random.uniform(0.0, 180.0) as f32;
            let scale = random.uniform(0.85, 1.15) as f32;
            let rest = FormationPose::new(target.position.x, target.position.y, rotation, scale, scale);
            rests.borrow_mut()[k] = rest;
            let path: Rc<dyn IArrivalPath> = Rc::new(SwayingFallArrival::new(&mut random, rest, arrival, 40.0, Some(air.clone())).unwrap());
            path
        })
        .unwrap();
        session.add_layer("Resting", ACCENT);
        session.add_layer("Falling", ACCENT);
        let rests = rests.borrow().clone();
        let falling_leaf = leaf.clone();
        let mut falling = |k: usize| vec![DrawingShape::from(PathShape::with_fill_color(falling_leaf.clone(), color_of(k)))];
        let formation = session.animations_mut().bind_formation(&members, "Resting", "Falling", |k| DrawingShape::from(PathShape::with_fill_color(leaf.clone(), color_of(k))).with_transform(rests[k].to_transform()), Some(&mut falling)).unwrap();
```

**Watch for.** The leaf geometry is a fill-only `PathShape::with_fill_color`
centred on the origin, so the same geometry serves both the travelling leaf
(posed by the binding) and the resting leaf (given the rest pose's transform).

## Combining motions

### Add and multiply motions with combining bindings

**When you want this.** One motion on top of another: a flutter added to a
swing, a heartbeat pulse multiplying a growing scale, a shake added to travel
along a path. `bind_with_mode(target, property, track, BindingMode::Add)` (or
`Multiply`) combines with whatever the other bindings set; a plain `bind` is
`Replace`. A function of the time is a track too: `BoundTrack::float_fn` and
`BoundTrack::point_fn`.

**The shape.** The result is (base x factors) + additions, whatever order the
bindings were made in - the flutter here is bound before the swing on purpose.
Each element is drawn round its own origin (or given an anchor) so rotation
and scale act about the right point.

**Code.**

The functions of time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/additive.rs
/// A quick flutter that swells and fades twice over the scene.
fn flutter(t: f64) -> f32 {
    (7.0 * (2.0 * PI * 3.2 * t).sin() * (PI * t / 4.0).sin().powi(2)) as f32
}

/// A heartbeat-like pulse about 1.
fn pulse(t: f64) -> f32 {
    (1.0 + 0.16 * (2.0 * PI * 1.5 * t).sin()) as f32
}

/// Two bursts of shaking, each rising and dying away over a second.
fn shake(t: f64) -> PointF {
    let envelope = if (2.0..3.0).contains(&t) { (PI * (t - 2.0)).sin() } else if (5.0..6.0).contains(&t) { (PI * (t - 5.0)).sin() } else { 0.0 };
    PointF::new((10.0 * envelope * (2.0 * PI * 13.0 * t).sin()) as f32, (10.0 * envelope * (2.0 * PI * 17.0 * t).cos()) as f32)
}
```

The bindings: Replace plus Add, Replace times Multiply, and a path travel plus
an added shake.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/additive.rs
        // Left: a pendulum drawn hanging from (0, 0) and placed at the pivot.
        let ghost = session.get_layer_mut("Ghosts").unwrap().add_element(pendulum(Color::from_rgba(132, 138, 164, 70), Color::from_rgba(132, 138, 164, 70)));
        session.animations_mut().bind(ghost, AnimatedProperty::Rotation, swing.clone()).unwrap();
        let swinging = session.get_layer_mut("Things").unwrap().add_element(pendulum(INK, ACCENT));
        session.animations_mut().bind_with_mode(swinging, AnimatedProperty::Rotation, BoundTrack::float_fn(flutter), BindingMode::Add).unwrap();
        session.animations_mut().bind(swinging, AnimatedProperty::Rotation, swing.clone()).unwrap();
        // Middle: a star scaled about its centre.
        let star_path = PathGeometry::star(STAR_CENTER, 100.0, 44.0, 5, 0.0).unwrap();
        let about_centre = DrawingTransform::IDENTITY.with_anchor(STAR_CENTER);
        let ghost_star = DrawingShape::from(PathShape::with_style(star_path.clone(), dashed(2.0, 6.0, 5.0), Some(Color::from_rgba(132, 138, 164, 160)), None, None)).with_transform(about_centre);
        let ghost_star = session.get_layer_mut("Ghosts").unwrap().add_element(ghost_star);
        session.animations_mut().bind(ghost_star, AnimatedProperty::Scale, grow.clone()).unwrap();
        let star = DrawingShape::from(PathShape::new(star_path, ShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgb(255, 176, 72)), is_filled: true }).unwrap()).with_transform(about_centre);
        let star = session.get_layer_mut("Things").unwrap().add_element(star);
        session.animations_mut().bind(star, AnimatedProperty::Scale, grow.clone()).unwrap();
        session.animations_mut().bind_with_mode(star, AnimatedProperty::Scale, BoundTrack::float_fn(pulse), BindingMode::Multiply).unwrap();
        // Right: a box (drawn round (0, 0)) going round the loop; shakes added on top.
        let ghost_box = session.get_layer_mut("Ghosts").unwrap().add_element(outline_rect(-22.0, -22.0, 44.0, 44.0, 2.0, Some(Color::from_rgba(132, 138, 164, 150)), 6.0));
        session.animations_mut().bind_along_path(ghost_box, &path, lap.clone(), PathTravelOptions::default()).unwrap();
        let square = session.get_layer_mut("Things").unwrap().add_element(fill_rect(-22.0, -22.0, 44.0, 44.0, Some(Color::from_rgb(120, 180, 255)), 6.0));
        session.animations_mut().bind_with_mode(square, AnimatedProperty::Position, BoundTrack::point_fn(shake), BindingMode::Add).unwrap();
        session.animations_mut().bind_along_path(square, &path, lap.clone(), PathTravelOptions::default()).unwrap();
```

Reading the combined values back for a read-out:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/additive.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        let transform = |id: ElementId| self.session.find_element(id).map_or(DrawingTransform::IDENTITY, |e| e.transform());
        let (rotation, scale, at) = (transform(self.pendulum).rotation(), transform(self.star).scale_x(), transform(self.square).translation());
        let sh = shake(seconds);
        let on_path = self.path.get_point_at(self.lap.evaluate(seconds).unwrap_or(0.0)).position;
        let readouts = [
            format!("{} + {} = {} deg", signed(self.swing.evaluate(seconds).unwrap_or(0.0)), signed(flutter(seconds)), signed(rotation)),
            format!("{:.3} x {:.3} = {:.3}", self.grow.evaluate(seconds).unwrap_or(0.0), pulse(seconds), scale),
            format!("({:.1}, {:.1}) + ({}, {}) = ({:.1}, {:.1})", on_path.x, on_path.y, signed(sh.x), signed(sh.y), at.x, at.y),
        ];
```

**Watch for.**
- Combinable properties: Rotation, Scale (and ScaleX / ScaleY), Opacity
  (clamped to 0..1 after combining) and Position on elements and layers;
  Rotation, Scale and Position on the camera.
- A camera zoom the combination makes zero or negative is refused; the camera
  keeps its last zoom.

**See also.** AGENT-README "COMBINED BINDINGS".

### Scale or rotate about a chosen point with a transform anchor

**Also seen in.** images.rs and effects_follow.rs (an anchor bound with a one-key
point track instead)

**When you want this.** A shape drawn in frame coordinates should scale or
turn about its own centre, not the origin. Give the element a transform with
an anchor (`DrawingTransform::IDENTITY.with_anchor(point)`), or draw it round
(0, 0) and place it with a translation.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/additive.rs
fn pendulum(rod: Color, bob: Color) -> DrawingShape {
    let mut group = DrawingGroup::new(None);
    group.add(line(0.0, 0.0, 0.0, 178.0, 3.0, Some(rod)));
    group.add(disc(0.0, 200.0, 24.0, Some(bob)));
    DrawingShape::from(group).with_transform(DrawingTransform::translate(PIVOT.x, PIVOT.y))
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/additive.rs
        // Middle: a star scaled about its centre.
        let star_path = PathGeometry::star(STAR_CENTER, 100.0, 44.0, 5, 0.0).unwrap();
        let about_centre = DrawingTransform::IDENTITY.with_anchor(STAR_CENTER);
        let ghost_star = DrawingShape::from(PathShape::with_style(star_path.clone(), dashed(2.0, 6.0, 5.0), Some(Color::from_rgba(132, 138, 164, 160)), None, None)).with_transform(about_centre);
```

## Asking paths about points

### Ask a path about points: inside, edge distance, nearest point

**When you want this.** Hit-testing, proximity, colouring by distance:
whether a point is inside an area, how far it is from the edge, where the
nearest edge point is. `contains`, `distance_to_edge`, `get_signed_distance`
(negative inside) and `get_nearest_point` answer on the flattened path.

**The shape.** The area is a star with a hole (`subtract`). A field of dots is
coloured once by signed distance in the constructor; each frame four probes
wander over it and are drawn with a ring of their edge distance and a line to
the nearest point.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_queries.rs
        let mut y = 120.0;
        while y <= 690.0 {
            let mut x = 30.0;
            while x <= 610.0 {
                let d = star.get_signed_distance(PointF::new(x, y), None).unwrap();
                let band = (d.abs() / 20.0).floor() as i32;
                let fade = (1.0 - band as f32 * 0.16).max(0.15);
                let color = if d < 0.0 { Color::from_rgba(90, 150, 255, (200.0 * fade) as u8) } else { Color::from_rgba(255, 150, 80, (150.0 * fade) as u8) };
                field.add_shape(disc(x, y, if band % 2 == 0 { 2.4 } else { 1.4 }, Some(color)));
                x += 15.0;
            }
            y += 15.0;
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_queries.rs
        // The probes: Lissajous wanderers over the star.
        for i in 0..4 {
            let phase = seconds * 2.0 * PI / 8.0;
            let probe = PointF::new(STAR_CENTER.x + (215.0 * (phase * (1 + i) as f64 + i as f64 * 1.3).sin()) as f32, STAR_CENTER.y + (200.0 * (phase * (2 + i % 2) as f64 + i as f64 * 0.7).sin()) as f32);
            let inside = star.contains(probe, None).unwrap();
            let edge = star.distance_to_edge(probe, None).unwrap();
            let nearest = star.get_nearest_point(probe, None).unwrap();
            let color = if inside { INSIDE } else { OUTSIDE };
            if edge > 1.0 {
                now.add_shape(ring(probe.x, probe.y, edge, 1.5, Some(if inside { Color::from_rgba(110, 220, 140, 150) } else { Color::from_rgba(240, 90, 100, 150) })));
            }
            now.add_shape(line(probe.x, probe.y, nearest.x, nearest.y, 1.5));
            now.add_shape(disc(nearest.x, nearest.y, 3.5, Some(INK)));
            now.add_shape(disc(probe.x, probe.y, 7.0, Some(color)));
            let d = star.get_signed_distance(probe, None).unwrap();
            now.add_shape(text(&format!("{}{:.1}", if d < 0.0 { "-" } else { "+" }, d.abs()), probe.x + 11.0, probe.y - 9.0, 14.0, color, TextAlign::Left));
        }
```

**Watch for.** Each query flattens the geometry again; for many questions of
one area use a `FormationArea`, which flattens once.

**See also.** AGENT-README "PATH COMBINING AND PATH QUERIES".

### Measure the gap between two areas, one of them moved by an offset

**When you want this.** Collision or clearance between a moving shape and a
fixed one, without rebuilding the moving geometry each frame. Keep the moving
shape as one geometry round (0, 0) and ask
`fixed.distance_with_offset(&moving, offset, tol)` - 0 when the areas touch or
overlap. `PathGeometry::rounded_polygon(&corners, radius)` makes the rounded
hexagon.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_queries.rs
        let star = PathGeometry::star(STAR_CENTER, 220.0, 100.0, 5, 0.0).unwrap().subtract(&PathGeometry::circle(STAR_CENTER, 46.0), None).unwrap();
        let corners: Vec<PointF> = (0..6).map(|i| {
            let a = i as f64 * PI / 3.0 + PI / 6.0;
            PointF::new(HEX_CENTER.x + (115.0 * a.cos()) as f32, HEX_CENTER.y + (115.0 * a.sin()) as f32)
        }).collect();
        let hexagon = PathGeometry::rounded_polygon(&corners, 18.0).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_queries.rs
        // The orbiting circle: one geometry round (0, 0), asked about at an offset.
        let angle = seconds * 2.0 * PI / 8.0;
        let reach = 190.0 + 75.0 * (seconds * 2.0 * PI / 2.6).sin() as f32;
        let offset = PointF::new(HEX_CENTER.x + reach * angle.cos() as f32, HEX_CENTER.y + 0.8 * reach * angle.sin() as f32);
        let gap = hexagon.distance_with_offset(orbiter, offset, None).unwrap();
        let touching = gap <= 0.0;
        now.add_shape(CircleShape::new(offset.x, offset.y, ORBIT_RADIUS, ShapeOptions { stroke_thickness: 1.0, color: Some(if touching { Color::from_rgba(240, 90, 100, 200) } else { Color::from_rgba(255, 176, 72, 170) }), is_filled: true }).unwrap());
```

**Watch for.** The distance is the only answer; the sample finds the nearest
pair of points itself by stepping between the two shapes' nearest points,
which works because both are convex.

## Showing and hiding layers

### Switch layers on and off with bool tracks

**When you want this.** Parts of the frame appear and disappear at exact
times - cards revealed one by one, a blinking sign, a layer shown for a moment.
Bind a `BoolTrack` to `AnimatedProperty::IsVisible` on
`BindingTarget::layer(name)`; a hidden layer is skipped entirely and switches
exactly at its keys.

**The shape.** A small helper turns (time, bool) pairs into a `BoolTrack`. A
looping track (`with_loop_mode(TrackLoopMode::Loop)`) blinks. The read-out
reads each layer's state back with `get_layer(name).is_visible()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layer_visibility.rs
fn bools(keys: &[(f64, bool)]) -> BoolTrack {
    let keys: Vec<(f64, bool, EasingKind)> = keys.iter().map(|(t, v)| (*t, *v, L)).collect();
    BoolTrack::from_keys(&keys).unwrap()
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layer_visibility.rs
        // Five cards, each on its own layer, fanned out.
        for (i, color) in CARD_COLORS.iter().enumerate() {
            let name = format!("Card {}", i + 1);
            let card = session.add_layer(&name, INK);
            let (x, y) = (50.0 + i as f32 * 44.0, 160.0 + i as f32 * 34.0);
            card.add_shape(fill_rect(x, y, 200.0, 130.0, Some(*color), 12.0));
            card.add_shape(outline_rect(x, y, 200.0, 130.0, 2.0, Some(Color::from_rgba(18, 20, 30, 200)), 12.0));
            card.add_shape(text(&format!("layer {}", i + 1), x + 16.0, y + 34.0, 20.0, fonts, Color::from_rgb(24, 24, 36), TextAlign::Left));
            session.animations_mut().bind(BindingTarget::layer(&name), AnimatedProperty::IsVisible, bools(&[(0.0, false), (0.5 + i as f64 * 0.6, true), (5.6 + (4 - i) as f64 * 0.3, false)])).unwrap();
            watched.push(name);
        }
        // The blinking sign.
        let on_air = session.add_layer("On air", INK);
        on_air.add_shape(fill_rect(530.0, 250.0, 220.0, 80.0, Some(Color::from_rgb(60, 20, 30)), 14.0));
        on_air.add_shape(outline_rect(530.0, 250.0, 220.0, 80.0, 3.0, Some(Color::from_rgb(240, 84, 110)), 14.0));
        on_air.add_shape(disc(570.0, 290.0, 14.0, Some(Color::from_rgb(255, 60, 70))));
        on_air.add_shape(text("ON AIR", 596.0, 302.0, 32.0, fonts, Color::from_rgb(255, 220, 220), TextAlign::Left));
        let blink = bools(&[(0.0, true), (0.5, false), (0.8, true)]).with_loop_mode(TrackLoopMode::Loop);
        session.animations_mut().bind(BindingTarget::layer("On air"), AnimatedProperty::IsVisible, blink).unwrap();
        watched.push("On air".to_string());
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layer_visibility.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        // Every watched layer's state, read back from the session.
        let states: Vec<(String, bool)> = self.watched.iter().map(|n| (n.clone(), self.session.get_layer(n).is_some_and(|l| l.is_visible()))).collect();
```

**Watch for.** A hidden layer is not drawn and not checked for safe areas, but
its bindings still apply. A layer can also be given a time window
(`set_time_window`) instead of a track.

**See also.** AGENT-README "LAYER VISIBILITY".

### Mask with a matte layer that stays hidden

**When you want this.** A layer is used only as a matte for another and must
not itself be seen - except perhaps for a moment. A layer named by
`DrawingMask::from_layer` masks whether it is shown or not, so its visibility
track controls only whether it is also drawn.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layer_visibility.rs
        // The matte: a word sliding across, on a layer that is hidden except for a moment near the end.
        let word = session.add_layer("Matte", Color::WHITE).add_element(text("MATTE", 1050.0, 320.0, 92.0, fonts, Color::WHITE, TextAlign::Center));
        session.animations_mut().bind(word, AnimatedProperty::Position, points(&[(0.0, -24.0, 0.0, L), (4.0, 24.0, 0.0, EasingKind::SineInOut), (8.0, -24.0, 0.0, EasingKind::SineInOut)])).unwrap();
        session.animations_mut().bind(BindingTarget::layer("Matte"), AnimatedProperty::IsVisible, bools(&[(0.0, false), (6.4, true), (7.4, false)])).unwrap();
        watched.push("Matte".to_string());
        let stripes = session.add_layer("Stripes", INK);
        let gradient = LinearGradientFill::from_colors(PointF::new(870.0, 0.0), PointF::new(1230.0, 0.0), Color::from_rgb(255, 120, 80), Color::from_rgb(120, 120, 255)).unwrap();
        stripes.add_shape(RectangleShape::with_fill(870.0, 170.0, 360.0, 240.0, gradient.into(), 0.0).unwrap());
        let mut moving = DrawingGroup::new(Some(Color::from_rgba(255, 255, 255, 120)));
        for i in 0..16 {
            moving.add(line(760.0 + i as f32 * 36.0, 420.0, 860.0 + i as f32 * 36.0, 160.0, 10.0, None));
        }
        let moving = stripes.add_element(moving);
        stripes.set_mask(Some(DrawingMask::from_layer("Matte", false)));
        session.animations_mut().bind(moving, AnimatedProperty::Position, points(&[(0.0, 0.0, 0.0, L), (8.0, 144.0, 0.0, L)])).unwrap();
```

**See also.** "Mask a group, a layer, and a layer through another layer's
matte" in BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md; "Switch layers on and off with bool
tracks".

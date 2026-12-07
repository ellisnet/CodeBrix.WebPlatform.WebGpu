# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: painting with GPU stroke sets

These recipes paint pictures with tens of thousands of brushstrokes drawn by
one instanced GPU draw: plain `BrushStrokeRecord` data wrapped in an
immutable `BrushStrokeSet`, brush tips made in code with an optional height
plane, source pictures made in code once per page, and records laid on a
seeded jittered grid. They go on to plan a painting the way a painter works -
direction fields from a picture's structure, from noise or from hand-placed
guides, a detail map for small strokes at the edges, and a `PaintingTimeline`
of stages that paints itself on as the clock runs and shows its stages as
named points on the clock.

Colour comes next: a limited palette and broken colour applied stroke by
stroke, perceptual mixing in Oklab and Oklch, and colours picked every frame
on the GPU from a still picture, from another session drawn into a picture
target, or from a 3D scene's texture. Strokes can follow animated parts,
boil or flow on the GPU, or morph stroke by stroke from one painting into
another; a layer can be lit with a canvas weave and paint thickness; and a
large still painting can be drawn from checkpoints, rebuilt only when the
settings that shape it change. Every frame stays a function of the time, so
pausing and seeking stay exact. Reach for this file when a picture should be
painted rather than drawn, or when a painting must stay cheap at video sizes.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Paint a picture with thousands of brushstrokes in one GPU draw](#paint-a-picture-with-thousands-of-brushstrokes-in-one-gpu-draw)
- [Make brush tips in code](#make-brush-tips-in-code)
- [Make a source picture in code once per page and share it](#make-a-source-picture-in-code-once-per-page-and-share-it)
- [Lay stroke records over a picture on a seeded jittered grid](#lay-stroke-records-over-a-picture-on-a-seeded-jittered-grid)
- [Lay strokes along a direction field from a picture, from noise or from guides](#lay-strokes-along-a-direction-field-from-a-picture-from-noise-or-from-guides)
- [Draw a direction field as ticks and a detail map as a wash to check a plan](#draw-a-direction-field-as-ticks-and-a-detail-map-as-a-wash-to-check-a-plan)
- [Plan a painting in stages that paints itself on as the clock runs](#plan-a-painting-in-stages-that-paints-itself-on-as-the-clock-runs)
- [Show a painting's stages as named points and live read-outs](#show-a-paintings-stages-as-named-points-and-live-read-outs)
- [Pull stroke colours through a limited palette and break them stroke by stroke](#pull-stroke-colours-through-a-limited-palette-and-break-them-stroke-by-stroke)
- [Mix colours in Oklab or Oklch and bind a colour that is a function of time](#mix-colours-in-oklab-or-oklch-and-bind-a-colour-that-is-a-function-of-time)
- [Pick stroke colours every frame from a live source](#pick-stroke-colours-every-frame-from-a-live-source)
- [Draw another session into a picture target as a colour or water source](#draw-another-session-into-a-picture-target-as-a-colour-or-water-source)
- [Anchor strokes to animated parts so they travel with what they depict](#anchor-strokes-to-animated-parts-so-they-travel-with-what-they-depict)
- [Make strokes boil or flow on the GPU](#make-strokes-boil-or-flow-on-the-gpu)
- [Turn one painting into another stroke by stroke](#turn-one-painting-into-another-stroke-by-stroke)
- [Light a painted layer with a canvas weave and paint thickness](#light-a-painted-layer-with-a-canvas-weave-and-paint-thickness)
- [Rebuild a drawn shape only when the settings that shape it change](#rebuild-a-drawn-shape-only-when-the-settings-that-shape-it-change)
- [Draw a large still painting from its checkpoints](#draw-a-large-still-painting-from-its-checkpoints)

## Related blueprints

- [BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md) - single brushstroke shapes, ownership maps and pixel planes on the CPU
- [BLUEPRINTS-Animation-WaterRipplesAndReflections.md](BLUEPRINTS-Animation-WaterRipplesAndReflections.md) - painted water: stroke sets over one ripple field, with a reflection of the painted bank
- [BLUEPRINTS-Animation-WipesBlendsAndLooks.md](BLUEPRINTS-Animation-WipesBlendsAndLooks.md) - the render-time looks (line, flat) a stroke set is drawn with, and rebuilding a session from its controls
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the clock, named points and statistics line the painting scenes rely on
- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - stacking source layers below and above the animation layer on one canvas
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Stroke sets, tips and pictures

### Paint a picture with thousands of brushstrokes in one GPU draw

**Also seen in.** checkpoints.rs (the same records at up to 60,000), live_pickup.rs, surface_finish.rs, painted_pond.rs

**When you want this.** A painterly picture made of many brushstrokes - tens
of thousands - that paints itself on as the clock runs. Drawing one shape per
stroke costs CPU work and a draw call per stroke every frame; a stroke set is
ONE element drawn by one instanced GPU draw, uploaded once, and the CPU's work
per frame does not grow with the number of strokes.

**The shape.** The scene makes plain `BrushStrokeRecord` data (centre, length,
width, angle, colour, tip, start and end times), sorts it by start, and wraps
it in an immutable `BrushStrokeSet`. Each frame it puts a `BrushStrokesShape`
of that set on the active layer with `DrawingSession::draw_brush_strokes`,
sets the session's time and renders. The set is rebuilt only when the stroke
count control changes; `set.started_count(t)` feeds a read-out.

**Code.**

The records: a left-to-right sweep of start times, then sorted by start so
the GPU draws only the records up to the last one started.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_sets.rs
/// The records of the scene at a count: the picture's colours, a left-to-right start sweep over
/// 18 s, 0.6 to 1.5 s each.
pub fn records(count: usize) -> Vec<BrushStrokeRecord> {
    let image = picture();
    let spacing = (AREA.width * AREA.height / count as f32).sqrt();
    let horizon = AREA.y + AREA.height * 0.42;
    let mut list = jittered_strokes(&image, AREA, count, 7, spacing * 3.6, spacing * 1.6, &|x, y| if y < horizon { 8.0 * ((x - AREA.x) / 160.0).sin() } else { -80.0 + 20.0 * ((x - AREA.x) / 50.0).sin() });
    let mut random = DrawingRandom::new(99);
    for r in list.iter_mut() {
        r.start = (r.center.x - AREA.x) / AREA.width * 18.0 + random.uniform(-0.4, 0.4) as f32;
        r.end = r.start + random.uniform(0.6, 1.5) as f32;
    }
    // Sorted by start: the GPU draws only the records up to the last one started.
    list.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap());
    list
}
```

The frame: the set is made again only for a new count and drawn as one shape.
A switch draws the same strokes one shape each instead (one `BrushStrokeShape`
per started record, made by `BrushStrokeRecord::to_shape(t)`, the record's
CPU twin, at a count that path can bear), so the two costs can be compared on
the page's statistics line.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_sets.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let count = self.settings.get("count") as usize;
        if self.set.as_ref().map(|(n, _)| *n) != Some(count) {
            self.set = Some((count, BrushStrokeSet::new(records(count)).unwrap()));
        }
        let set = self.set.as_ref().unwrap().1.clone();
        self.started = set.started_count(seconds);
        let picture_on = self.settings.on("picture");
        let picture_layer = self.painting.get_layer_mut("Picture").unwrap();
        picture_layer.clear();
        if picture_on {
            let image = ImageSource::from_plane_image(&picture()).unwrap();
            picture_layer.add_shape(ImageShape::new(image, AREA, ImageShapeOptions { tint: Some(Color::from_rgba(255, 255, 255, 110)), ..Default::default() }).unwrap());
        }
        let per_shape = self.settings.on("old-path");
        let paint = self.painting.get_layer_mut("Paint").unwrap();
        paint.clear();
        self.shapes_drawn = 0;
        if per_shape {
            // ONE SHAPE PER STROKE: one BrushStrokeShape per started record, every frame.
            let step = (set.len() / PER_SHAPE_COUNT).max(1);
            for r in set.records().iter().step_by(step).take(PER_SHAPE_COUNT).filter(|r| r.has_started(seconds)) {
                paint.add_shape(r.to_shape(seconds).unwrap());
                self.shapes_drawn += 1;
            }
        }
        if !per_shape {
            let mut shape = BrushStrokesShape::new(set, self.options()).unwrap();
            if self.settings.on("tips") {
                shape = shape.with_tips(self.tips.clone());
            }
            self.painting.draw_brush_strokes(shape);
        }
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        self.painting.set_time(seconds);
        let paint = match self.settings.get("look") as usize {
            1 => SessionPaint::Flat,
            2 => SessionPaint::Line(ink(1.5, true, false)),
            _ => SessionPaint::AsAuthored,
        };
        self.painting.render_with(scene, width, height, &SessionRenderOptions { include_background: false, paint, ..Default::default() });
    }
```

The same render shows a RENDER-TIME LOOK: `render_with` takes a
`SessionPaint` - `Flat` draws every stroke in its own colour without its tip,
`Line` leaves the stroke set out - without changing the session.

**Watch for.**
- A set is immutable and uploaded to the GPU once; to change strokes, make a
  new set (a new upload). Two sets made apart are never equal.
- Records are drawn in record order, and only up to the last one that has
  started: sort by start, or the GPU draws more than it needs.
- With the set, `stroke_draws` is 1 and `draw_calls` stays small at any
  count; the `RenderStats` fields `stroke_uploads` and `tip_uploads` show
  when a set or its tips go up to the GPU.

**See also.** "Make brush tips in code", "Lay stroke records over a picture on
a seeded jittered grid"; AGENT-README.txt, PAINTERLY STROKE SETS ON THE GPU and
RENDER-TIME LOOKS.

### Make brush tips in code

**Also seen in.** every stroke-set scene uses `bristle_tips()`; surface_finish.rs and painted_pond.rs use `bristle_tips_with_height()`

**When you want this.** Strokes that look like bristle marks rather than flat
plateaus. The crate ships no artwork and no brush styles: the tips are the
application's own pictures, made in code here (no image files to serve).

**The shape.** A `BrushTip` is a coverage `DrawingPlane` (0..1) and an
optional height plane; `BrushTips::new((width, height), &tips)` packs them
(power-of-two sides). A record's `tip` is 1-based into the list (0 means a
solid stroke). The tip's x runs along the stroke and its y across it. The
height plane is what a surface finish lights.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted.rs
/// Brush tips made in code: bristle ridges across the stroke (a soft edge times a ripple whose
/// phase and count differ per tip), fading a little towards the tail. Four tips of 64 x 16.
pub fn bristle_tips() -> BrushTips {
    make_bristle_tips(false)
}

/// The same bristle tips with a HEIGHT plane each (for a surface finish): the paint stands highest
/// on the ridges and at the head, where the brush set it down, and thins out towards the edges and
/// the tail.
pub fn bristle_tips_with_height() -> BrushTips {
    make_bristle_tips(true)
}

fn make_bristle_tips(with_height: bool) -> BrushTips {
    let (w, h) = (64u32, 16u32);
    let tips: Vec<BrushTip> = (0..4)
        .map(|k| {
            let ridges = 7.0 + 3.0 * k as f32;
            let mut data = Vec::with_capacity((w * h) as usize);
            let mut heights = Vec::with_capacity((w * h) as usize);
            for y in 0..h {
                for x in 0..w {
                    let across = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
                    let along = (x as f32 + 0.5) / w as f32;
                    let edge = (1.0 - across * across).max(0.0).sqrt();
                    let ripple = 0.7 + 0.3 * (across * ridges + k as f32 * 1.7 + along * 2.0).sin();
                    let dry = 1.0 - 0.35 * along * (0.5 + 0.5 * (across * 23.0 + k as f32).sin());
                    data.push((edge * ripple * dry).clamp(0.0, 1.0));
                    // Ridges stand up, the head is thickest, the edges and the tail thin out.
                    let ridge = 0.45 + 0.55 * (0.5 + 0.5 * (across * ridges + k as f32 * 1.7 + along * 2.0).sin());
                    heights.push((edge.powf(0.7) * ridge * (1.0 - 0.6 * along)).clamp(0.0, 1.0));
                }
            }
            let height = if with_height { Some(DrawingPlane::from_data(w, h, heights).unwrap()) } else { None };
            BrushTip::new(DrawingPlane::from_data(w, h, data).unwrap(), height)
        })
        .collect();
    BrushTips::new((w, h), &tips).unwrap()
}
```

Hand them to a shape with `with_tips`, and give each record a tip number:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted_pond.rs
/// When a stroke paints on: `at` seconds, for about half a second; or always whole.
fn timed(records: &mut [BrushStrokeRecord], paint_on: bool, at: &dyn Fn(&BrushStrokeRecord, f32) -> f32) {
    let mut random = DrawingRandom::new(9);
    for r in records.iter_mut() {
        r.tip = 1 + (r.seed % 4) as u16;
        if paint_on {
            r.start = at(r, random.next_single());
            r.end = r.start + 0.5;
        } else {
            r.start = BrushStrokeRecord::ALWAYS;
            r.end = BrushStrokeRecord::ALWAYS;
        }
    }
}
```

**Watch for.**
- Each side of a tip must be a power of two (here 64 x 16), and a record's tip
  number is 1-based.
- A tip's height is lit fine feature by fine feature under a surface finish;
  ridges in a height plane show as lines. The sample's height plane rides the
  same ripple as the coverage on purpose (bristle ridges stand up).

**See also.** AGENT-README.txt, PAINTERLY STROKE SETS ON THE GPU (BRUSH TIPS)
and THE SURFACE FINISH.

### Make a source picture in code once per page and share it

**Also seen in.** painted.rs `dusk_picture`, `bank_picture`, `pond_pictures`; direction_fields.rs `structure_picture`; colour_rules.rs `landscape`

**When you want this.** Several scenes paint, pick colours from, or plan
from the same picture, and the picture is made in code (no artwork to fetch).
Making it costs CPU time, so make it once, on first use, and hand out clones.

**The shape.** A `DrawingPlaneImage` (float RGBA) filled per pixel with
`fill_with`, then drawn into with small helpers; a `thread_local!` slot holds
it, and an accessor builds it on first call. A WebAssembly page runs on one
thread, so a thread-local is the page-wide cache.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted.rs
thread_local! {
    static PICTURE: std::cell::RefCell<Option<DrawingPlaneImage>> = const { std::cell::RefCell::new(None) };
}

/// The picture of [`iris_field`], made once per page and shared by the scenes.
pub fn picture() -> DrawingPlaneImage {
    PICTURE.with(|p| p.borrow_mut().get_or_insert_with(iris_field).clone())
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted.rs
/// THE PICTURE: a sky (deep blue to a pale horizon, a low warm sun), a meadow darkening towards
/// the front, and about sixty iris-like flowers - green blades and stems, three purple / blue
/// petals and a yellow beard each - larger and lower the nearer they are. Seeded: the same every
/// time.
pub fn iris_field() -> DrawingPlaneImage {
    let (w, h) = PICTURE_SIZE;
    let horizon = h as f32 * 0.42;
    let mut image = DrawingPlaneImage::new(w, h).unwrap();
    image.fill_with(|x, y| {
        let (u, v) = (x as f32 / w as f32, y as f32);
        let c = if v < horizon {
            let t = v / horizon;
            let sky = mix([0.16, 0.30, 0.68], [0.86, 0.80, 0.74], t * t);
            let sun = (1.0 - (((u - 0.78) * 1.6).powi(2) + ((t - 0.62) * 0.9).powi(2)).sqrt() / 0.08).clamp(0.0, 1.0);
            mix(sky, [1.0, 0.86, 0.55], sun)
        } else {
            let t = (v - horizon) / (h as f32 - horizon);
            let ripple = 0.5 + 0.5 * ((u * 31.0 + t * 7.0).sin() * (t * 23.0).cos());
            mix(mix([0.42, 0.56, 0.30], [0.12, 0.30, 0.12], t), [0.30, 0.48, 0.20], ripple * 0.35)
        };
        [c[0], c[1], c[2], 1.0]
    });
    let mut random = DrawingRandom::new(31);
    let mut flowers: Vec<(f32, f32, f32)> = (0..60)
        .map(|_| {
            let depth = random.next_single();
            let y = horizon + 14.0 + depth * (h as f32 - horizon - 20.0);
            (random.uniform(0.0, w as f64) as f32, y, 0.45 + depth * 1.1)
        })
        .collect();
    flowers.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for (x, y, s) in flowers {
        let stem_top = (x, y - 26.0 * s);
        for k in 0..3 {
            let lean = (k as f32 - 1.0) * 9.0 * s + random.uniform(-3.0, 3.0) as f32;
            segment(&mut image, (x + (k as f32 - 1.0) * 2.0, y), (x + lean, y - random.uniform(18.0, 30.0) as f32 * s), 3.2 * s, [0.18, 0.46, 0.20]);
        }
        segment(&mut image, (x, y), stem_top, 1.6 * s, [0.22, 0.50, 0.22]);
        let hue = random.next_single();
        let petal = mix([0.42, 0.22, 0.70], [0.28, 0.34, 0.86], hue);
        let dark = mix(petal, [0.12, 0.06, 0.26], 0.45);
        let (hx, hy) = (stem_top.0, stem_top.1 - 3.0 * s);
        ellipse(&mut image, hx - 4.5 * s, hy + 2.5 * s, 4.0 * s, 2.2 * s, 0.6, dark);
        ellipse(&mut image, hx + 4.5 * s, hy + 2.5 * s, 4.0 * s, 2.2 * s, -0.6, dark);
        ellipse(&mut image, hx, hy - 2.0 * s, 2.6 * s, 5.0 * s, 0.0, petal);
        ellipse(&mut image, hx, hy + 1.0 * s, 1.2 * s, 1.0 * s, 0.0, [0.98, 0.84, 0.30]);
    }
    image
}
```

A picture with a CLEAR ground (alpha = coverage) is made the same way, with a
compositing helper that adds to the alpha:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted.rs
/// [`over`] for a picture on a clear ground: the cover adds to the alpha (straight colour).
fn over_clear(image: &mut DrawingPlaneImage, x: i32, y: i32, color: [f32; 3], coverage: f32) {
    let (w, h) = image.size();
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 || coverage <= 0.0 {
        return;
    }
    let c = coverage.min(1.0);
    let old = image.get_pixel(x as u32, y as u32).unwrap();
    let alpha = old[3] + (1.0 - old[3]) * c;
    let keep = if alpha > 0.0 { old[3] * (1.0 - c) / alpha } else { 0.0 };
    let _ = image.set_pixel(x as u32, y as u32, [color[0] + (old[0] - color[0]) * keep, color[1] + (old[1] - color[1]) * keep, color[2] + (old[2] - color[2]) * keep, alpha]);
}
```

Turn a plane image into something a shape can draw with
`ImageSource::from_plane_image(&picture())`.

**See also.** AGENT-README.txt, PIXEL PLANES and PICTURES AND SPRITES.

### Lay stroke records over a picture on a seeded jittered grid

**Also seen in.** stroke_sets.rs, colour_rules.rs, live_pickup.rs, surface_finish.rs, stroke_transition.rs

**When you want this.** A quick painterly rendering of a picture: a stroke
over every cell of a grid, each taking the picture's colour under its centre,
with a direction that can vary by place. Seeded, so the same inputs give the
same strokes every time and on every machine.

**The shape.** A helper makes `count` records over a destination rectangle;
`pick` reads the picture's nearest pixel under a point of that rectangle; an
`angle(x, y)` closure gives each stroke its direction (horizontal in a sky,
upright in a meadow). Times are left at "always whole"; the caller sets
`start` and `end` when the strokes should paint on.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted.rs
/// The picture's colour (nearest pixel) under a point of `area`, the rectangle the picture is
/// laid over.
pub fn pick(image: &DrawingPlaneImage, area: RectangleF, x: f32, y: f32) -> Color {
    let (w, h) = image.size();
    let px = (((x - area.x) / area.width) * w as f32).floor().clamp(0.0, w as f32 - 1.0) as u32;
    let py = (((y - area.y) / area.height) * h as f32).floor().clamp(0.0, h as f32 - 1.0) as u32;
    let p = image.get_pixel(px, py).unwrap();
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::from_rgb(byte(p[0]), byte(p[1]), byte(p[2]))
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted.rs
/// `count` stroke records on a seeded jittered grid over `area`, each with the picture's colour
/// under its centre, `angle(x, y)` degrees, a slight bend, one of the four tips (1-based) and a
/// seed of its own; times ALWAYS (whole) - the caller sets start / end.
pub fn jittered_strokes(image: &DrawingPlaneImage, area: RectangleF, count: usize, seed: i64, length: f32, width: f32, angle: &dyn Fn(f32, f32) -> f32) -> Vec<BrushStrokeRecord> {
    let cols = ((count as f32 * area.width / area.height).sqrt()).ceil().max(1.0) as usize;
    let rows = count.div_ceil(cols);
    let (cw, ch) = (area.width / cols as f32, area.height / rows as f32);
    let mut random = DrawingRandom::new(seed);
    let mut records = Vec::with_capacity(count);
    for i in 0..count {
        let (c, r) = (i % cols, i / cols);
        let x = area.x + (c as f32 + random.next_single()) * cw;
        let y = area.y + (r as f32 + random.next_single()) * ch;
        let scale = 0.75 + 0.5 * random.next_single();
        let mut record = BrushStrokeRecord::new(PointF::new(x, y), length * scale, width * scale, angle(x, y) + random.uniform(-12.0, 12.0) as f32, pick(image, area, x, y));
        record.bend = random.uniform(-0.12, 0.12) as f32;
        record.tip = 1 + (i % 4) as u16;
        record.load = 0.9;
        record.seed = i as u32;
        records.push(record);
    }
    records
}
```

A caller passes the angle as a closure of the stroke's place:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_transition.rs
/// The two paintings' records at `count` strokes each.
fn noon(count: usize) -> Vec<BrushStrokeRecord> {
    let spacing = (AREA.width * AREA.height / count as f32).sqrt();
    let horizon = AREA.y + AREA.height * 0.42;
    jittered_strokes(&picture(), AREA, count, 7, spacing * 3.4, spacing * 1.5, &|x, y| if y < horizon { 8.0 * ((x - AREA.x) / 160.0).sin() } else { -80.0 + 20.0 * ((x - AREA.x) / 50.0).sin() })
}

fn dusk(count: usize) -> Vec<BrushStrokeRecord> {
    let spacing = (AREA.width * AREA.height / count as f32).sqrt();
    let horizon = AREA.y + AREA.height * 0.58;
    jittered_strokes(&dusk_picture(), AREA, count, 8, spacing * 3.4, spacing * 1.5, &|x, y| if x < AREA.x + AREA.width * 0.42 && y > horizon - 70.0 && y < horizon + 10.0 { -90.0 } else { 3.0 * ((y - AREA.y) / 90.0).sin() })
}
```

**Watch for.** `DrawingRandom` is the crate's seeded random source; use it
(not a time-seeded generator) so a painting is identical on every load, which
is what makes it exact under seeking and testable by pixel hash.

**See also.** "Lay strokes along a direction field from a picture, from noise
or from guides" for the planned layout the crate offers instead of a grid.

## Planning a painting

### Lay strokes along a direction field from a picture, from noise or from guides

**Also seen in.** painting_timeline.rs (structure and a fixed guide), painted_pond.rs (structure blended with a level field), travelling_strokes.rs (noise)

**When you want this.** Strokes that follow the form of what they paint -
along a picture's edges, swirling round a point, lying along a horizon -
instead of a grid with hand-written angles. The crate plans a painting on the
CPU once, seeded, so the same inputs always give the same strokes.

**The shape.** A `DirectionField` is a grid of directions with a strength over
a destination rectangle. It comes from a picture's structure
(`from_picture`), from noise (`from_noise`) or from hand-placed
`DirectionGuide`s (`from_guides`); `blend` mixes two by a weight plane (noise
where the structure is weak). `StrokeLayout::fill` then places records over a
`FormationArea` along the field, with one Vec of records per size band and
colours from a closure. `tip` is set on the records afterwards, and each Vec
becomes a `BrushStrokeSet`.

**Code.**

Panel 1: the picture's structure, noise where it is weak, and a detail map
that puts a band of small strokes at the edges over broad strokes everywhere:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/direction_fields.rs
fn build(settings: &Settings, picture: &DrawingPlaneImage) -> Built {
    let jitter = settings.get("angle-jitter");
    // PANEL 1: the picture's structure, noise where it is weak, the detail map's two bands.
    let p = PANELS[0];
    let structure = DirectionField::from_picture(picture, p, PictureFieldOptions { field_size: Some((80, 60)), smoothing: settings.get("smoothing") }).unwrap();
    let noise = DirectionField::from_noise((40, 30), p, DrawingNoiseKind::Gradient, 7, 0.01, NoiseFieldOptions::default()).unwrap();
    let mut weak = DrawingPlane::new(80, 60).unwrap();
    weak.fill_with(|x, y| 1.0 - structure.strength_at(p.x + (x as f32 + 0.5) * p.width / 80.0, p.y + (y as f32 + 0.5) * p.height / 60.0));
    let field1 = structure.blend(&noise, &weak).unwrap();
    let detail = DetailMap::from_picture_edges(picture, 2.0).unwrap();
    let area = |r: RectangleF| FormationArea::from_geometry(&PathGeometry::rectangle(r), None).unwrap();
    let small = StrokeSize { min_detail: settings.get("min-detail"), variation: 0.2, ..StrokeSize::new(7.0, 2.5, 4.0) };
    let options = StrokeLayoutOptions { sizes: vec![StrokeSize::new(18.0, 5.0, 9.0), small], angle_jitter: jitter, ..Default::default() };
    let bands = StrokeLayout::fill(&area(p), &field1, Some((&detail, p)), &|x, y| pick(picture, p, x, y), &options).unwrap();
    let counts1 = (bands[0].len(), bands[1].len());
    let mut first: Vec<BrushStrokeRecord> = bands.into_iter().flatten().collect();
    tip_all(&mut first);
```

Panel 3: a field from guides - two swirls, a horizon, a radial burst and a
weak fixed background:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/direction_fields.rs
    // PANEL 3: hand-placed guides.
    let p = PANELS[2];
    let horizon_y = p.y + p.height * 0.62;
    let guides = [
        DirectionGuide::Around { center: PointF::new(p.x + 100.0, p.y + 80.0), reach: 120.0, inward: 0.0, weight: 1.0 },
        DirectionGuide::Around { center: PointF::new(p.x + 290.0, p.y + 100.0), reach: 120.0, inward: settings.get("inward"), weight: 1.0 },
        DirectionGuide::Along { path: PathGeometry::parse(&format!("M {} {} L {} {}", p.x, horizon_y, p.right(), horizon_y - 10.0)).unwrap(), reach: 40.0, weight: 1.0 },
        DirectionGuide::Radial { center: PointF::new(p.x + 300.0, p.y + 250.0), reach: 50.0, weight: 1.0 },
        DirectionGuide::Fixed { angle: 0.0, center: PointF::new(p.x, p.y), reach: f32::INFINITY, weight: 0.2 },
    ];
    let field3 = DirectionField::from_guides((60, 45), p, &guides).unwrap();
```

Every band becomes part of one set, drawn as one shape (here with flow on the
noise panel):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/direction_fields.rs
        let strokes = self.painting.get_layer_mut("Strokes").unwrap();
        strokes.clear();
        for (i, set) in built.sets.iter().enumerate() {
            let flow = (i == 1 && s.on("flow")).then(|| StrokeFlow { speed: 0.2, turn: 30.0, ..StrokeFlow::default() });
            let shape = BrushStrokesShape::new(set.clone(), BrushStrokesOptions { head_softness: 0.1, flow, ..Default::default() }).unwrap().with_tips(self.tips.clone());
            strokes.add_shape(shape);
        }
```

**Watch for.**
- A direction has no head: angles are in (-90, 90], and the field stores
  doubled angles, so there are no flips where a direction wraps from 179 to 1
  degree.
- `StrokeLayoutOptions::sizes` is empty by default: give at least one
  `StrokeSize`. A band with `min_detail` above 0 is placed only where the
  detail map reaches it, so give it the detail map with its destination.
- The layout is CPU work: the scene does it on a settings change (a `dirty`
  flag), never per frame.

**See also.** "Plan a painting in stages that paints itself on as the clock
runs"; AGENT-README.txt, PLANNING A PAINTING.

### Draw a direction field as ticks and a detail map as a wash to check a plan

**When you want this.** Tuning a painting's plan: seeing where the field
points and where the detail map is high, on top of the strokes.

**The shape.** `field.angle_at(x, y)` gives the direction at a point; short
lines on a 20-unit grid show it. The detail map is a plain `DrawingPlane` of
0..1; its values become the alpha of a white RGBA picture
(`ImageSource::from_rgba_vec`) laid over the panel.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/direction_fields.rs
        let over = self.painting.get_layer_mut("Over").unwrap();
        over.clear();
        if s.on("detail") {
            let (w, h) = (built.detail.width(), built.detail.height());
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    let v = built.detail.get(x, y).unwrap_or(0.0).clamp(0.0, 1.0);
                    rgba.extend_from_slice(&[255, 255, 255, (v * 230.0) as u8]);
                }
            }
            let wash = ImageSource::from_rgba_vec(rgba, w, h).unwrap();
            over.add_shape(fill_rect(PANELS[0].x, PANELS[0].y, PANELS[0].width, PANELS[0].height, Some(Color::from_rgba(0, 0, 0, 150)), 0.0));
            over.add_shape(ImageShape::new(wash, PANELS[0], ImageShapeOptions::default()).unwrap());
        }
        if s.on("ticks") {
            for (i, p) in PANELS.iter().enumerate() {
                let mut y = p.y + 10.0;
                while y < p.bottom() {
                    let mut x = p.x + 10.0;
                    while x < p.right() {
                        let a = built.fields[i].angle_at(x, y).to_radians();
                        let (dx, dy) = (4.0 * a.cos(), 4.0 * a.sin());
                        over.add_shape(line(x - dx, y - dy, x + dx, y + dy, 1.5, Some(Color::from_rgba(230, 230, 230, 220))));
                        x += 20.0;
                    }
                    y += 20.0;
                }
            }
        }
```

### Plan a painting in stages that paints itself on as the clock runs

**When you want this.** A painting that is painted in front of the viewer the
way a painter works - a broad wash, then a block-in from the centre out, then
detail from dark to light, then highlights - and that can be scrubbed to any
moment and show exactly the picture playing to that moment shows.

**The shape.** Each stage's strokes come from `StrokeLayout::fill` (a wash of
big horizontal strokes from a fixed guide, a block-in along the picture's
structure, detail where the detail map is high, highlights filtered by
luminance). A `PaintingTimeline` gets one `PaintingStage` per stage - a name,
the first and last start time, the seconds per stroke, and a `StrokeOrder` -
and `schedule` turns one list per stage into ONE set sorted by start.
`add_cues` writes a cue per stage onto an `AnimationTimeline`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painting_timeline.rs
/// The planned painting: the stroke set and the cues of its stages.
pub fn plan(image: &DrawingPlaneImage) -> (BrushStrokeSet, AnimationTimeline) {
    let area = FormationArea::from_geometry(&PathGeometry::rectangle(AREA), None).unwrap();
    let colour = |x: f32, y: f32| pick(image, AREA, x, y);
    // WASH: big horizontal strokes.
    let flat = DirectionField::from_guides((8, 6), AREA, &[DirectionGuide::Fixed { angle: 0.0, center: PointF::new(AREA.x, AREA.y), reach: f32::INFINITY, weight: 1.0 }]).unwrap();
    // The wash's big strokes are centred a little inside the painting so they do not spill far past it.
    let inner = FormationArea::from_geometry(&PathGeometry::rectangle(RectangleF::new(AREA.x + 28.0, AREA.y + 10.0, AREA.width - 56.0, AREA.height - 20.0)), None).unwrap();
    let wash = StrokeLayout::fill(&inner, &flat, None, &colour, &StrokeLayoutOptions { sizes: vec![StrokeSize::new(70.0, 24.0, 26.0)], angle_jitter: 4.0, seed: 1, ..Default::default() }).unwrap().remove(0);
    // BLOCK-IN: medium strokes along the picture's structure.
    let structure = DirectionField::from_picture(image, AREA, PictureFieldOptions { field_size: Some((120, 68)), smoothing: 3.0 }).unwrap();
    let block_in = StrokeLayout::fill(&area, &structure, None, &colour, &StrokeLayoutOptions { sizes: vec![StrokeSize::new(26.0, 9.0, 11.0)], seed: 2, ..Default::default() }).unwrap().remove(0);
    // DETAIL: small strokes where the detail map is high.
    let detail_map = DetailMap::from_picture_edges(image, 1.5).unwrap();
    let detail = StrokeLayout::fill(&area, &structure, Some((&detail_map, AREA)), &colour, &StrokeLayoutOptions { sizes: vec![StrokeSize { min_detail: 0.25, variation: 0.2, ..StrokeSize::new(10.0, 3.2, 4.5) }], seed: 3, ..Default::default() }).unwrap().remove(0);
    // HIGHLIGHTS: small strokes where the picture is light.
    let highlights: Vec<BrushStrokeRecord> = StrokeLayout::fill(&area, &structure, None, &colour, &StrokeLayoutOptions { sizes: vec![StrokeSize::new(9.0, 3.0, 6.0)], seed: 4, ..Default::default() })
        .unwrap()
        .remove(0)
        .into_iter()
        .filter(|r| luminance(r.color) > 0.62)
        .collect();
    let mut painting = PaintingTimeline::new();
    for (name, first, last, seconds) in STAGES {
        let stage = PaintingStage::new(name, first, last, seconds);
        let stage = match name {
            "block-in" => stage.with_order(StrokeOrder::Positional(Box::new(CenterOutArrivalOrder::new(false)))),
            "detail" => stage.with_order(StrokeOrder::DarkToLight),
            "highlights" => stage.with_order(StrokeOrder::LightToDark),
            _ => stage,
        };
        painting.add_stage(stage).unwrap();
    }
    let tipped = |mut list: Vec<BrushStrokeRecord>| {
        for r in list.iter_mut() {
            r.tip = 1 + (r.seed % 4) as u16;
        }
        list
    };
    let set = painting.schedule(vec![tipped(wash), tipped(block_in), tipped(detail), tipped(highlights)], 11).unwrap();
    let mut cues = AnimationTimeline::new(62.0, 60.0).unwrap();
    painting.add_cues(&mut cues).unwrap();
    (set, cues)
}
```

The plan is made on the first frame and drawn as one shape; after that a frame
is just the set at the session's time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painting_timeline.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        if self.planned.is_none() {
            let planned = plan(&picture());
            let shape = BrushStrokesShape::new(planned.0.clone(), BrushStrokesOptions { head_softness: 0.15, ..Default::default() }).unwrap().with_tips(self.tips.clone());
            let paint = self.painting.get_layer_mut("Paint").unwrap();
            paint.add_shape(shape);
            self.planned = Some(planned);
            self.apply_settings(&self.settings.clone());
        }
```

**Watch for.**
- The frame is a function of the time alone: no replay, no state carried
  from frame to frame, so dragging the scene-time scrubber back shows exactly
  the earlier state.
- `StrokeOrder::Positional` takes any arrival order of the formations module
  (here `CenterOutArrivalOrder`).

**See also.** "Show a painting's stages as named points and live read-outs";
AGENT-README.txt, PLANNING A PAINTING (THE PAINTING TIMELINE).

### Show a painting's stages as named points and live read-outs

**Also seen in.** stroke_transition.rs (`time_points` for "first", "halfway", "second")

**When you want this.** A scrubbable painting whose stage starts should be
one click away, and a read-out of which stages are painting now.

**The shape.** The scene returns its stage starts from `time_points`; the page
defines each as a named point on the canvas clock and shows a button that
seeks to it. The cues `add_cues` wrote answer `is_active_at(t)`, and the
read-outs list them with their start and end.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painting_timeline.rs
    fn time_points(&self) -> Vec<(String, f64)> {
        STAGES.iter().map(|(name, first, _, _)| (name.to_string(), *first)).collect()
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painting_timeline.rs
    fn active(&self) -> String {
        let Some((_, cues)) = self.planned.as_ref() else { return String::new() };
        let names: Vec<&str> = cues.cues().iter().filter(|c| c.is_active_at(self.seconds)).map(|c| c.name()).collect();
        if names.is_empty() { "none".to_string() } else { names.join(", ") }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painting_timeline.rs
    fn readouts(&self) -> Vec<Readout> {
        let Some((set, cues)) = self.planned.as_ref() else { return Vec::new() };
        vec![
            Readout::new("time-exact", "Scene time (exact)", format!("{}", self.seconds)),
            Readout::new("records", "Strokes in the set", set.len()),
            Readout::new("started", "Started now", set.started_count(self.seconds)),
            Readout::new("active", "Stages painting now", self.active()),
            Readout::new("cues", "Cues (add_cues)", cues.cues().iter().map(|c| format!("{} {:.1}-{:.1}", c.name(), c.start_time(), c.end_time())).collect::<Vec<_>>().join("; ")),
        ]
    }
```

**See also.** "Plan a painting in stages that paints itself on as the clock
runs"; "Give a scene its own controls, legend and read-outs on the page" in
BLUEPRINTS-ApplicationAndBuild.md.

## Colour

### Pull stroke colours through a limited palette and break them stroke by stroke

**Also seen in.** live_pickup.rs (the same rules run on the GPU for picked colours)

**When you want this.** A painting that reads as made with a few pigments
(posterised, or keeping gradations between pairs of pigments), or whose colour
vibrates from stroke to stroke without changing the overall value.

**The shape.** `ColorRules` holds an optional `PaintPalette` (pigments, a
snap 0..1 and a `PaletteMode`) and an optional `BrokenColor` (hue, chroma and
lightness ranges and a seed). `rules.apply(colour, seed)` is called on each
record's colour with the record's own seed before the set is made, so the
variation is the same every time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_rules.rs
fn rules(settings: &Settings, which: usize) -> ColorRules {
    let palette = PaintPalette { pigments: PIGMENTS.to_vec(), snap: settings.get("snap"), mode: if settings.get("mode") >= 0.5 { PaletteMode::MixOfTwo } else { PaletteMode::Nearest } };
    let broken = BrokenColor { hue: settings.get("hue"), chroma: settings.get("chroma"), lightness: settings.get("lightness"), seed: 1 };
    match which {
        1 => ColorRules { palette: Some(palette), broken: None },
        2 => ColorRules { palette: None, broken: Some(broken) },
        3 => ColorRules { palette: Some(palette), broken: Some(broken) },
        _ => ColorRules::default(),
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_rules.rs
    fn refill(&mut self) {
        let layer = self.painting.get_layer_mut("Strokes").unwrap();
        layer.clear();
        for which in 0..4 {
            let p = panel(which);
            let rules = rules(&self.settings, which);
            let mut records = jittered_strokes(&self.picture, p, 2600, 5, 15.0, 5.5, &|_, y| if y < p.y + p.height * 0.6 { 4.0 } else { -12.0 });
            for r in records.iter_mut() {
                r.color = rules.apply(r.color, r.seed);
                r.load = 1.0;
            }
            layer.add_shape(fill_rect(p.x, p.y, p.width, p.height, Some(Color::from_rgb(40, 40, 46)), 0.0));
            layer.add_shape(BrushStrokesShape::new(BrushStrokeSet::new(records).unwrap(), BrushStrokesOptions { head_softness: 0.1, ..Default::default() }).unwrap().with_tips(self.tips.clone()));
        }
        self.dirty = false;
    }
```

**Watch for.** On the GPU (picked colours), the cost of `MixOfTwo` grows with
the number of pigment PAIRS: keep those palettes small.

**See also.** "Pick stroke colours every frame from a live source";
AGENT-README.txt, COLOUR: RULES, PERCEPTUAL MIXING AND COLOUR AS A FUNCTION OF
TIME.

### Mix colours in Oklab or Oklch and bind a colour that is a function of time

**When you want this.** A colour change that does not pass through grey - blue
to yellow half way is grey in sRGB and stays colourful in Oklab - on an
animated colour, a gradient or a colour ramp. Every default stays sRGB; the
perceptual spaces are opt-in.

**The shape.** `ColorMix::mix(a, b, t, space)` mixes in a `ColorInterpolation`
space. `BoundTrack::color_fn` binds a layer's `AnimatedProperty::Color` to a
closure of the session time (no keyframes). `LinearGradientFill::
with_interpolation` and `ColorRamp::with_interpolation` opt a gradient and a
ramp in; a ramp and a fill agree when both choose the same space.

**Code.**

A layer per space, its colour computed from the time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_rules.rs
        // The bars: a layer each, its colour bound to a function of the time.
        for (k, (space, name)) in SPACES.iter().enumerate() {
            let layer_name = format!("Bar {name}");
            let bar = session.add_layer(&layer_name, Color::WHITE);
            bar.add_shape(fill_rect(110.0, 372.0 + k as f32 * 64.0, 500.0, 40.0, None, 6.0));
            let space = *space;
            session
                .animations_mut()
                .bind(BindingTarget::layer(&layer_name), AnimatedProperty::Color, BoundTrack::color_fn(move |t| {
                    let phase = (t / 6.0).rem_euclid(1.0) as f32;
                    let wave = 1.0 - (2.0 * phase - 1.0).abs();
                    ColorMix::mix(BLUE, YELLOW, wave, space)
                }))
                .unwrap();
        }
```

A gradient in each space with a ramp strip under it that must match it:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_rules.rs
        for (k, (space, name)) in SPACES.iter().enumerate() {
            let y = 372.0 + k as f32 * 64.0;
            label(labels, fonts, name, 40.0, y + 26.0, 15.0, INK, TextAlign::Left);
            label(labels, fonts, name, 660.0, y + 22.0, 15.0, INK, TextAlign::Left);
            // The gradient and its ramp strip.
            let fill = LinearGradientFill::from_colors(PointF::new(730.0, 0.0), PointF::new(1230.0, 0.0), BLUE, YELLOW).unwrap().with_interpolation(*space);
            labels.add_shape(RectangleShape::with_fill(730.0, y, 500.0, 30.0, fill.into(), 0.0).unwrap());
            let ramp = ColorRamp::from_colors(&[BLUE, YELLOW]).unwrap().with_interpolation(*space);
            for i in 0..20 {
                labels.add_shape(fill_rect(730.0 + i as f32 * 25.0, y + 34.0, 25.0, 14.0, Some(ramp.at((i as f64 + 0.5) / 20.0)), 0.0));
            }
        }
```

The read-out shows the three midpoints:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_rules.rs
    fn readouts(&self) -> Vec<Readout> {
        let mid = |space| {
            let c = ColorMix::mix(BLUE, YELLOW, 0.5, space);
            format!("({},{},{})", c.r, c.g, c.b)
        };
        vec![Readout::new("midpoints", "Blue -> yellow at 0.5: sRGB / Oklab / Oklch", format!("{} {} {}", mid(ColorInterpolation::Srgb), mid(ColorInterpolation::Oklab), mid(ColorInterpolation::Oklch)))]
    }
```

**Watch for.** Oklch goes round the hue circle by the shorter arc (blue to
yellow passes through green). The sRGB bar passes through grey half way; the
Oklab bar stays colourful.

**See also.** AGENT-README.txt, COLOUR (PERCEPTUAL MIXING, COLOUR AS A FUNCTION
OF TIME).

### Pick stroke colours every frame from a live source

**Also seen in.** painted_pond.rs is the still-picture alternative (colours picked once, on the CPU, when the records are made)

**When you want this.** A painted version of something that moves - an
animation, a 3D scene, a video frame - where the strokes stay put and their
colours follow the source every frame, with no stroke uploaded again.

**The shape.** The stroke set keeps its records (their own colours are the
fallback). `BrushStrokesShape::with_color(StrokeColor::Picked(pickup))` makes
the GPU read the colour under each stroke from a `StrokeColorSource` laid over
`place`: a still `Picture(ImageSource)`, a `Target(PictureTarget)` another
session draws into this frame, or a `Texture(ExternalPicture)` an application
rendered. `StrokePickup` also carries `taps` (1, 3 or 5 samples along the
stroke), `own_weight` (lean towards the record's own colour) and optional
colour `rules`. The scene tells the source layers which picture it wants this
frame through shared flags (next recipe).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let shared = sources();
        let source = self.settings.get("source") as usize;
        let show_source = self.settings.get("view") >= 0.5;
        // Ask the source layers for their pictures (the layers below draw them from the next
        // frame on, the layer above in this one).
        shared.want_session.set(source == 1);
        shared.want_scene3d.set(source == 2);
        shared.show_scene3d.set(source == 2 && show_source);
        let count = self.settings.get("count") as usize;
        if self.set.as_ref().map(|(n, _)| *n) != Some(count) {
            self.set = Some((count, records(count)));
        }
        let set = self.set.as_ref().expect("made above").1.clone();
        let (color_source, name) = match source {
            1 => (Some(StrokeColorSource::Target(shared.target.clone())), "moving session (PictureTarget)"),
            2 => (shared.external.borrow().clone().map(StrokeColorSource::Texture), "3D scene (ExternalPicture)"),
            _ => (Some(StrokeColorSource::Picture(self.still.clone())), "still picture (ImageSource)"),
        };
        self.source_name = name;
        self.waiting = color_source.is_none();
        let source_layer = self.painting.get_layer_mut("Source").expect("made in new");
        source_layer.clear();
        // The 3D picture is shown by the layer above (Scene3dDisplay).
        if show_source && source == 1 {
            source_layer.add_shape(ImageShape::from_picture_target(&shared.target, AREA, ImageSampling::Linear).expect("a valid area"));
        } else if show_source && source == 0 {
            source_layer.add_shape(ImageShape::new(self.still.clone(), AREA, ImageShapeOptions::default()).expect("a valid area"));
        }
        let paint = self.painting.get_layer_mut("Paint").expect("made in new");
        paint.clear();
        if !show_source {
            if let Some(color_source) = color_source {
                let pickup = StrokePickup { taps: self.settings.get("taps") as u32, own_weight: self.settings.get("own"), rules: self.rules(), ..StrokePickup::new(color_source, AREA) };
                let shape = BrushStrokesShape::new(set, BrushStrokesOptions::default()).expect("a set").with_tips(self.tips.clone()).with_color(StrokeColor::Picked(pickup));
                match shape {
                    Ok(shape) => {
                        self.painting.set_active_layer("Paint");
                        self.painting.draw_brush_strokes(shape);
                    }
                    Err(error) => self.reports = vec![error],
                }
            }
        }
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        self.painting.set_time(seconds);
        self.painting.render(scene, width, height);
        let reports = self.painting.take_reports();
        if !reports.is_empty() {
            self.reports = reports;
        }
    }
```

**Watch for.**
- `with_color` returns a `Result` (an unusable pickup is refused); the scene
  shows the error in a read-out instead of panicking.
- The 3D texture does not exist until the 3D layer has drawn once, so the
  source is `None` for a frame and the scene says so ("not made yet").
- After `render`, `session.take_reports()` gives what the session reported
  once (a pickup that reads a picture target drawn ABOVE it, for example).
- Picked colours are the mean of a few point samples, not an area mean, and
  CPU and GPU agree within float rounding, not bit for bit.

**See also.** "Render a 3D scene of the graphics crate into a texture the
animation crate reads" in BLUEPRINTS-ScenesAndModels.md, for the 3D source this
scene picks from; AGENT-README.txt, LIVE COLOUR SOURCES AND PICTURE TARGETS.

### Draw another session into a picture target as a colour or water source

**When you want this.** One drawing reads another drawing made in the SAME
frame - strokes coloured by a moving landscape, water heights drawn by a
session - exact under pause and seek.

**The shape.** A `PictureTarget` (a GPU picture of a fixed size) is shared
through a page-wide `thread_local!`. `AnimationLayer::to_picture(target,
closure)` is a canvas layer that draws its closure's scene into the target
instead of onto the canvas; `source_layers()` returns it (and the 3D layers)
split into "below" and "above" lists, and the page stacks them around the
catalogue's layer in `CanvasLayers` - the picture layer BELOW the layer that
reads it. A `Cell<bool>` flag, set by the scene each frame and cleared with
`replace(false)` by the layer, makes the source draw only while the scene is
on show, so other scenes pay nothing.

**Code.**

What the source layers share with the scene:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
/// What the source layers share with the scene: the picture target, the 3D scene's picture, and
/// the flags the scene sets every frame it is drawn (the layers below read them one frame later,
/// the layer above in the same frame).
pub struct LiveSources {
    target: PictureTarget,
    want_session: Cell<bool>,
    want_scene3d: Cell<bool>,
    show_scene3d: Cell<bool>,
    scene3d: RefCell<Scene3d>,
    external: RefCell<Option<ExternalPicture>>,
    models: RefCell<Option<SceneModelBytes>>,
}

thread_local! {
    static SOURCES: Rc<LiveSources> = Rc::new(LiveSources {
        target: PictureTarget::new(SOURCE_SIZE.0, SOURCE_SIZE.1).expect("640 x 360 is a valid picture size"),
        want_session: Cell::new(false),
        want_scene3d: Cell::new(false),
        show_scene3d: Cell::new(false),
        scene3d: RefCell::new(Scene3d::default()),
        external: RefCell::new(None),
        models: RefCell::new(None),
    });
}

fn sources() -> Rc<LiveSources> {
    SOURCES.with(|s| s.clone())
}
```

The layers: the picture layer draws only when asked, at the picture's size
(the closure's `frame.info.width` and `height` ARE the picture's):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
/// The layers this scene needs beside the catalogue's: (below it, above it).
pub fn source_layers() -> (Vec<RendererHandle>, Vec<RendererHandle>) {
    let shared = sources();
    // THE MOVING SESSION, drawn into the picture target every frame this scene asks for it.
    let mut session = DrawingSession::new(DrawingSessionOptions { calibration_size: (FRAME_WIDTH, FRAME_HEIGHT), layer_opacity: 255, background_fill_color: Color::from_rgb(20, 30, 60), ..DrawingSessionOptions::default() });
    session.add_layer("Landscape", Color::WHITE);
    let flags = shared.clone();
    let picture_layer = AnimationLayer::to_picture(shared.target.clone(), move |frame, scene| {
        if !flags.want_session.replace(false) {
            return;
        }
        moving_painting(&mut session, frame.info.time);
        session.render_with_background(scene, frame.info.width, frame.info.height);
    });
    let below = vec![RendererHandle::new(picture_layer), RendererHandle::new(Scene3dLayer { shared: shared.clone() })];
    let above = vec![RendererHandle::new(Scene3dDisplay { shared, sprites: None, graphics: None })];
    (below, above)
}

/// The moving painting at `time` (catalogue seconds: a function of the frame's time only, so a
/// pause holds it and a seek repeats it): a sky, a sun crossing it, a cloud, a river and stems.
fn moving_painting(session: &mut DrawingSession, time: f64) {
```

To show the target itself (the "the source itself" view), an image shape draws
a picture target like any picture:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
        // The 3D picture is shown by the layer above (Scene3dDisplay).
        if show_source && source == 1 {
            source_layer.add_shape(ImageShape::from_picture_target(&shared.target, AREA, ImageSampling::Linear).expect("a valid area"));
        } else if show_source && source == 0 {
            source_layer.add_shape(ImageShape::new(self.still.clone(), AREA, ImageShapeOptions::default()).expect("a valid area"));
        }
```

**Watch for.**
- Listed BELOW its readers in `CanvasLayers`, a picture layer is read in the
  same frame; listed above, its readers get the previous frame's picture
  (transparent on the first).
- A flag set in `render` reaches a layer below only from the NEXT frame (that
  layer has already drawn this one); a layer above sees it in the same frame.
  So a source the scene asks for from below starts one frame late.
- A `to_picture` layer is a whole second drawing with its own renderer: half
  the canvas size is plenty for a colour source. Its pixels are on the GPU
  only, so the FLAT look draws it transparent.

**See also.** "Pick stroke colours every frame from a live source"; "Stack
source layers below and above the animation layer on one canvas" in
BLUEPRINTS-GpuSetupAndSurfaces.md; AGENT-README.txt, LIVE COLOUR SOURCES AND
PICTURE TARGETS.

## Strokes that move

### Anchor strokes to animated parts so they travel with what they depict

**When you want this.** A painted figure that moves - an arm swinging, a hem
fluttering - where the brushwork must move WITH the parts instead of being
laid out again every frame (which fizzes). One stroke set covers the whole
figure and each stroke follows its part.

**The shape.** The parts are ordinary elements of a session layer with
Position and Rotation tracks bound to them; drawn at opacity 0 they move but
do not show. Once, from a template session, `painting::element_area` gives
each part's area in its own coordinates and `StrokeLayout::fill` lays strokes
in it. Each record's `anchors` index a list of `StrokeAnchor::FollowElement`
values given to the shape with `with_anchors`; `anchor_blend` mixes two
anchors' transforms (the hem's strokes stretch between the robe and the hem).

**Code.**

The parts and their bound movement:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
fn sway() -> PointTrack {
    let keys = [(0.0, PointF::new(-60.0, 0.0), EasingKind::SineInOut), (3.0, PointF::new(60.0, -6.0), EasingKind::SineInOut), (6.0, PointF::new(-60.0, 0.0), EasingKind::SineInOut)];
    PointTrack::from_keys(&keys).unwrap().with_loop_mode(TrackLoopMode::Loop)
}

fn swing(keys: &[(f64, f32)]) -> FloatTrack {
    let keys: Vec<(f64, f32, EasingKind)> = keys.iter().map(|(t, v)| (*t, *v, EasingKind::SineInOut)).collect();
    FloatTrack::from_keys(&keys).unwrap().with_loop_mode(TrackLoopMode::Loop)
}

/// The figure's parts as elements of the session's "Figure" layer (drawn at `opacity`), with
/// their bound movement.
fn add_parts(session: &mut DrawingSession, opacity: f32) -> Parts {
    let layer = session.get_layer_mut("Figure").unwrap();
    let robe_shape = polygon(&[PointF::new(580.0, 300.0), PointF::new(700.0, 300.0), PointF::new(760.0, 560.0), PointF::new(520.0, 560.0)], Some(Color::from_rgb(170, 40, 50)));
    let robe = layer.add_element(DrawingShape::from(robe_shape).with_opacity(opacity));
    let head = layer.add_element(DrawingShape::from(disc(640.0, 255.0, 42.0, Some(Color::from_rgb(230, 190, 150)))).with_opacity(opacity).with_transform(DrawingTransform::rotate(0.0, PointF::new(640.0, 295.0))));
    let arm = layer.add_element(DrawingShape::from(fill_rect(690.0, 305.0, 150.0, 34.0, Some(Color::from_rgb(190, 60, 60)), 16.0)).with_opacity(opacity).with_transform(DrawingTransform::rotate(0.0, PointF::new(700.0, 322.0))));
    let hem_shape = polygon(&[PointF::new(520.0, 560.0), PointF::new(760.0, 560.0), PointF::new(790.0, 640.0), PointF::new(490.0, 640.0)], Some(Color::from_rgb(220, 170, 60)));
    let hem = layer.add_element(DrawingShape::from(hem_shape).with_opacity(opacity).with_transform(DrawingTransform::rotate(0.0, PointF::new(640.0, 560.0))));
    let mut a = session.animations_mut();
    for id in [robe, head, arm, hem] {
        a.bind(id, AnimatedProperty::Position, sway()).unwrap();
    }
    a.bind(head, AnimatedProperty::Rotation, swing(&[(0.0, -6.0), (1.5, 6.0), (3.0, -6.0)])).unwrap();
    a.bind(arm, AnimatedProperty::Rotation, swing(&[(0.0, -70.0), (1.0, 15.0), (2.0, -70.0)])).unwrap();
    a.bind(hem, AnimatedProperty::Rotation, swing(&[(0.0, -7.0), (0.4, 6.0), (0.8, -7.0)])).unwrap();
    Parts { robe, head, arm, hem }
}
```

The layout, per part, with the hem's two-anchor blend:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
/// The strokes of every part for a layout seed: one list, each record anchored to its part.
fn layout(areas: &[(FormationArea, Color, u16)], seed: i64) -> Vec<BrushStrokeRecord> {
    let field = DirectionField::from_noise((46, 50), FIGURE, DrawingNoiseKind::Gradient, 5, 0.01, NoiseFieldOptions { turns: 0.35, base_angle: 90.0, ..Default::default() }).unwrap();
    let mut all = Vec::new();
    for (k, (area, color, anchor)) in areas.iter().enumerate() {
        let options = StrokeLayoutOptions { sizes: vec![StrokeSize::new(13.0, 4.5, 4.2)], seed: seed * 7 + k as i64, ..Default::default() };
        let base = *color;
        let bands = StrokeLayout::fill(area, &field, None, &|x, y| shade(base, x, y), &options).unwrap();
        for mut r in bands.into_iter().flatten() {
            r.tip = 1 + (r.seed % 4) as u16;
            if *anchor == 3 {
                // The hem: blended between the robe (0) and the hem (3) by the distance from its top.
                r.anchors = [0, 3];
                r.anchor_blend = ((r.center.y - 560.0) / 70.0).clamp(0.0, 1.0);
            } else {
                r.anchors = [*anchor, *anchor];
            }
            all.push(r);
        }
    }
    all
}
```

The parts' areas, measured once from a template session at time 0:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
        if self.areas.is_empty() {
            // The parts' areas in their OWN coordinates, once (element_area of a template session).
            let mut template = crate::demo::create_session(1280, 720, Color::TRANSPARENT, &self.fonts);
            template.add_layer("Figure", Color::WHITE);
            let parts = add_parts(&mut template, 1.0);
            let list = [(parts.robe, Color::from_rgb(170, 40, 50), 0u16), (parts.head, Color::from_rgb(230, 190, 150), 1), (parts.arm, Color::from_rgb(190, 60, 60), 2), (parts.hem, Color::from_rgb(220, 170, 60), 3)];
            self.areas = list.iter().map(|(id, c, a)| (element_area(&template, *id, 0.0).unwrap(), *c, *a)).collect();
        }
```

The session the scene draws: the same parts, the anchors in the same order as
the records' anchor numbers, the shape on the same layer as the elements:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
    /// The session with the parts and the stroke shape for the current settings and set.
    fn build(&self, set: &BrushStrokeSet) -> DrawingSession {
        let mut session = crate::demo::create_session(1280, 720, Color::TRANSPARENT, &self.fonts);
        session.add_layer("Figure", Color::WHITE);
        let parts = add_parts(&mut session, if self.settings.on("parts") { 0.45 } else { 0.0 });
        let s = &self.settings;
        let boil = (s.get("mode") as usize == 2).then(|| StrokeBoil { rate: s.get("rate"), offset: s.get("offset"), turn: s.get("turn"), ..StrokeBoil::default() });
        let flow = s.on("flow").then(|| StrokeFlow { turn: s.get("flow-turn"), speed: s.get("flow-speed"), ..StrokeFlow::default() });
        let anchors = vec![StrokeAnchor::FollowElement(parts.robe), StrokeAnchor::FollowElement(parts.head), StrokeAnchor::FollowElement(parts.arm), StrokeAnchor::FollowElement(parts.hem)];
        let shape = BrushStrokesShape::new(set.clone(), BrushStrokesOptions { head_softness: 0.1, boil, flow, ..Default::default() }).unwrap().with_tips(self.tips.clone()).with_anchors(anchors).unwrap();
        session.draw_brush_strokes(shape);
        session
    }
```

**Watch for.**
- `FollowElement` follows the element's OWN transform at the session's time,
  drawn or not; put the stroke shape at the same level (layer or group) as the
  element. It does not follow its parents' transforms or changes of shape
  inside the element.
- An element id the session does not have is reported once through
  `session.take_reports()` and acts as no transform.
- Strong turns between the two blended anchors narrow the stroke.

**See also.** "Make strokes boil or flow on the GPU"; AGENT-README.txt,
PAINTERLY STROKE SETS ON THE GPU (ANCHORS) and PLANNING A PAINTING
(`element_area`).

### Make strokes boil or flow on the GPU

**Also seen in.** direction_fields.rs (flow on the noise panel), painted_pond.rs (boil at 10 a second)

**When you want this.** A hand-made, lively look - strokes jittering a few
times a second ("boil"), or neighbouring strokes turning together under a
slow noise ("flow") - without uploading the strokes again. Both are computed
on the GPU from the session's time, so pausing freezes them and a seek shows
the same jitter.

**The shape.** `BrushStrokesOptions` carries `boil: Option<StrokeBoil>` and
`flow: Option<StrokeFlow>`; the scene builds them from its controls. The
"regenerated each frame" mode, shown for contrast, makes a new layout seed
from `strokes::boil_epoch(seconds, 60.0)` - a time-derived number that stays
fixed while the clock is paused.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
const CONTROLS: &[Control] = &[
    Control::Choice { key: "mode", label: "Mode", options: &[("regenerated each frame", 0.0), ("anchored", 1.0), ("anchored + boil", 2.0)], default: 2.0 },
    Control::Choice { key: "rate", label: "Boil rate", options: &[("0", 0.0), ("8", 8.0), ("10", 10.0), ("12", 12.0), ("24", 24.0)], default: 10.0 },
    Control::Slider { key: "offset", label: "Boil offset", min: 0.0, max: 3.0, step: 0.25, default: 1.0 },
    Control::Slider { key: "turn", label: "Boil turn", min: 0.0, max: 10.0, step: 0.5, default: 3.0 },
    Control::Toggle { key: "flow", label: "Flow", default: false },
    Control::Slider { key: "flow-turn", label: "Flow turn", min: 0.0, max: 40.0, step: 1.0, default: 30.0 },
    Control::Slider { key: "flow-speed", label: "Flow speed", min: 0.0, max: 1.0, step: 0.05, default: 0.2 },
    Control::Toggle { key: "parts", label: "Show the vector parts under the strokes", default: false },
];
```

The options from those controls (part of the `build` shown in "Anchor strokes
to animated parts so they travel with what they depict"):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
        let s = &self.settings;
        let boil = (s.get("mode") as usize == 2).then(|| StrokeBoil { rate: s.get("rate"), offset: s.get("offset"), turn: s.get("turn"), ..StrokeBoil::default() });
        let flow = s.on("flow").then(|| StrokeFlow { turn: s.get("flow-turn"), speed: s.get("flow-speed"), ..StrokeFlow::default() });
        let anchors = vec![StrokeAnchor::FollowElement(parts.robe), StrokeAnchor::FollowElement(parts.head), StrokeAnchor::FollowElement(parts.arm), StrokeAnchor::FollowElement(parts.hem)];
        let shape = BrushStrokesShape::new(set.clone(), BrushStrokesOptions { head_softness: 0.1, boil, flow, ..Default::default() }).unwrap().with_tips(self.tips.clone()).with_anchors(anchors).unwrap();
```

The contrasting mode: a new random layout (a new set, a new upload) whenever
the epoch moves:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/travelling_strokes.rs
        let regenerate = self.settings.get("mode") as usize == 0;
        // Regenerated: a new layout seed every 60th of a second of clock time (frozen when paused).
        self.epoch = if regenerate { boil_epoch(seconds, 60.0) } else { 0 };
        if self.set.is_none() || (regenerate && self.epoch != self.built_epoch) || self.session.is_none() {
            let set = BrushStrokeSet::new(layout(&self.areas, if regenerate { self.epoch + 1 } else { 0 })).unwrap();
            self.session = Some(self.build(&set));
            self.set = Some(set);
            self.built_epoch = self.epoch;
        }
```

**Watch for.**
- A boil rate of 8 to 12 a second reads as hand-drawn; the regenerated mode
  costs a stroke upload every frame (`stroke_uploads` 1), the anchored modes
  none.
- Boil and flow make a set "move with the time", so a checkpoint cache is
  refused for it (see "Draw a large still painting from its checkpoints").

**See also.** AGENT-README.txt, PAINTERLY STROKE SETS ON THE GPU (BOIL, FLOW).

### Turn one painting into another stroke by stroke

**When you want this.** A transition between two paintings that reads as
painting - strokes sliding, turning and changing colour into their place in
the second painting, unpaired strokes painting themselves off or on - instead
of a cross-dissolve, scrubbable both ways.

**The shape.** `BrushStrokeMorph::pair(&from, &to, StrokePairingOptions {
search_radius, color_weight, seed })` pairs the strokes of two sets once.
`BrushStrokesShape::morph(morph, options, spread)` draws every slot in one
draw at a fraction; the spread is an arrival order and an amount that sends
the change across the picture as a wave. The fraction is either fixed on the
shape (`with_morph_fraction`) or bound to a track on the element
(`AnimatedProperty::MorphFraction`), so it is a function of the time.

**Code.**

The fraction track (0 at 1 s, 1 at 7 s, held, back at 15 s):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_transition.rs
    /// The fraction track of the clock mode.
    fn track() -> FloatTrack {
        FloatTrack::from_keys(&[(1.0, 0.0, EasingKind::Linear), (7.0, 1.0, EasingKind::CubicInOut), (9.0, 1.0, EasingKind::Linear), (15.0, 0.0, EasingKind::CubicInOut)]).unwrap()
    }
```

Drawing the transition (the rest of `build` above), with the other choices
of the "Show" control drawing either painting alone or both for a
cross-dissolve:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_transition.rs
        let morph = self.morph.as_ref().unwrap().1.clone();
        let paint = self.painting.get_layer_mut("Paint").unwrap();
        paint.clear();
        let second = self.second.get_layer_mut("Paint").unwrap();
        second.clear();
        self.painting.animations_mut().clear();
        match self.settings.get("show") as u32 {
            1 => {
                let shape = self.tipped(BrushStrokesShape::new(from, self.options()).unwrap());
                self.painting.draw_brush_strokes(shape);
            }
            2 => {
                let shape = self.tipped(BrushStrokesShape::new(to, self.options()).unwrap());
                self.painting.draw_brush_strokes(shape);
            }
            3 => {
                let first = self.tipped(BrushStrokesShape::new(from, self.options()).unwrap());
                self.painting.draw_brush_strokes(first);
                let other = self.tipped(BrushStrokesShape::new(to, self.options()).unwrap());
                self.second.draw_brush_strokes(other);
            }
            _ => {
                let spread_amount = self.settings.get("spread");
                let spread: Option<(Box<dyn IArrivalOrder>, f32)> = if spread_amount > 0.0 {
                    let order: Box<dyn IArrivalOrder> = match self.settings.get("sweep") as u32 {
                        1 => Box::new(DirectionalArrivalOrder::new(90.0, 0.0).unwrap()),
                        2 => Box::new(CenterOutArrivalOrder::new(false)),
                        _ => Box::new(DirectionalArrivalOrder::new(0.0, 0.0).unwrap()),
                    };
                    Some((order, spread_amount))
                } else {
                    None
                };
                let mut shape = self.tipped(BrushStrokesShape::morph(morph, self.options(), spread).unwrap());
                let slider = self.settings.get("mode") >= 0.5;
                if slider {
                    shape = shape.with_morph_fraction(self.settings.get("fraction"));
                }
                let id = self.painting.draw_brush_strokes(shape);
                if !slider {
                    self.painting.animations_mut().bind(id, AnimatedProperty::MorphFraction, StrokeTransitionScene::track()).unwrap();
                }
            }
        }
        self.built = Some(key);
    }
```

The cross-dissolve draws the second session over the first at the fraction,
through a render option:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_transition.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.build();
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        self.painting.set_time(seconds);
        self.painting.render_with(scene, width, height, &SessionRenderOptions { include_background: false, ..Default::default() });
        self.dissolve = self.fraction_at(seconds);
        if self.settings.get("show") as u32 == 3 {
            self.second.set_time(seconds);
            self.second.render_with(scene, width, height, &SessionRenderOptions { include_background: false, opacity: self.dissolve, ..Default::default() });
        }
    }
```

**Watch for.**
- At fraction 0 and 1 the canvas is exactly each painting (compare with the
  "Show" control's "alone" choices); scrubbing back plays the transition
  backwards exactly.
- Pairing is greedy, not optimal; very different stroke counts paint many
  strokes off or on; checkpoints are refused for a morph.
- `animations_mut().clear()` is called before a rebuild so an old
  MorphFraction binding does not linger on a new element.

**See also.** AGENT-README.txt, STROKE-LEVEL TRANSITIONS.

## Finish and cost

### Light a painted layer with a canvas weave and paint thickness

**Also seen in.** painted_pond.rs (the finish as a switch on both water-carrying layers)

**When you want this.** A painting that looks painted on canvas: the weave
showing through thin paint, thick paint standing up where strokes overlap,
ridges catching a light from one direction with a small sheen.

**The shape.** A layer's `set_surface_finish(Some(SurfaceFinish { .. }))`
lights what that layer drew. Only the layer's stroke sets have thickness (each
stroke's tip HEIGHT times coverage, load, opacity and impasto, piling up where
strokes overlap), so the tips are the height-carrying ones; shapes, pictures
and ownership maps on a finished layer show only the weave. The finish is a plain value: the scene computes it from its controls
and the time (the light circling), and sets it again only when it changed.

**Code.**

The finish from the controls, with two presets:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/surface_finish.rs
    /// The finish the controls give at `seconds` (the light circles on the scene's time).
    fn finish(&self, seconds: f64) -> SurfaceFinish {
        let s = &self.settings;
        let mut finish = SurfaceFinish {
            light_angle: if s.on("circle") { ((seconds * 20.0) % 360.0) as f32 } else { s.get("angle") },
            light_elevation: s.get("elevation"),
            relief: s.get("relief"),
            impasto: s.get("impasto"),
            gloss: s.get("gloss"),
            weave: s.on("weave").then(|| CanvasWeave { spacing: s.get("spacing"), depth: s.get("depth"), irregularity: s.get("irregularity"), ..CanvasWeave::default() }),
        };
        match s.get("preset") as usize {
            1 => {
                finish.impasto = 1.5;
                finish.relief = 1.1;
                finish.gloss = 0.3;
            }
            2 => {
                finish.impasto = 0.0;
                finish.relief = 0.35;
                finish.gloss = 0.05;
                if let Some(weave) = finish.weave.as_mut() {
                    weave.depth = 0.2;
                }
            }
            _ => {}
        }
        finish
    }
```

The ground and the strokes on ONE layer, and the finish set on both layers
when it changes; a refused finish is kept as a read-out:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/surface_finish.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let count = self.settings.get("count") as usize;
        if self.set.as_ref().map(|(n, _)| *n) != Some(count) {
            let image = picture();
            let spacing = (PAINTING.width * PAINTING.height / count as f32).sqrt();
            let horizon = PAINTING.y + PAINTING.height * 0.42;
            let records = jittered_strokes(&image, PAINTING, count, 23, spacing * 3.8, spacing * 1.7, &|x, y| if y < horizon { 10.0 * ((x - PAINTING.x) / 140.0).sin() } else { -76.0 + 22.0 * ((x - PAINTING.x) / 45.0).sin() });
            let set = BrushStrokeSet::new(records).expect("valid records");
            // The canvas ground under the paint, then the strokes, on ONE layer (a finished layer is
            // lit where it drew; its stroke sets give it thickness).
            let layer = self.painting.get_layer_mut("Painting").expect("made in new");
            layer.clear();
            layer.add_shape(fill_rect(PAINTING.x, PAINTING.y, PAINTING.width, PAINTING.height, Some(Color::from_rgb(222, 212, 190)), 0.0));
            self.painting.set_active_layer("Painting");
            self.painting.draw_brush_strokes(BrushStrokesShape::new(set.clone(), BrushStrokesOptions::default()).expect("a set").with_tips(self.tips.clone()));
            self.set = Some((count, set));
        }
        let finish = self.settings.on("finish").then(|| self.finish(seconds));
        let current = finish;
        if self.applied != current {
            self.errors.clear();
            for name in ["Painting", "Weave only"] {
                if let Err(error) = self.painting.get_layer_mut(name).expect("made in new").set_surface_finish(current) {
                    self.errors.push(error);
                }
            }
            self.applied = current;
        }
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        self.painting.set_time(seconds);
        self.painting.render(scene, width, height);
    }
```

**Watch for.**
- The finish rides the layer's effect group: a layer that already has
  effects, frame operations, a transition or water takes no further nesting
  level; a plain layer takes one. The LINE and FLAT looks draw no finish (an
  authored layer keeps it), and turning effects off drops it.
- Cost: the layer's stroke sets are drawn a second time each frame into a
  height record (2 bytes per pixel of the renderer's targets), plus a few
  texture reads per pixel of the layer.
- The height ignores clips and masks: a stroke clipped by a mask still raises
  relief at the mask's edge.
- The finish shows only where the layer drew: put the canvas ground on the
  same layer as the strokes.

**See also.** "Make brush tips in code" (`bristle_tips_with_height`);
AGENT-README.txt, THE SURFACE FINISH.

### Rebuild a drawn shape only when the settings that shape it change

**Also seen in.** checkpoints.rs, stroke_transition.rs, direction_fields.rs and colour_rules.rs (a `dirty` flag set in `apply_settings`), water scenes (`dirty`)

**When you want this.** A scene whose controls change some expensive thing
(a stroke set, a pairing, a layout) but also cheap per-frame things. Rebuilding
on every frame would cost uploads and defeat caches that key on the shape
staying the same.

**The shape.** The scene keeps the `Settings` its shape was built from as a
key. Before comparing, it copies the current settings and zeroes the keys that
do not shape the drawing (they are applied per frame); only a different key
rebuilds. A finer key does the same for a costlier part (the stroke pairing).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/stroke_transition.rs
    fn build(&mut self) {
        let mut key = self.settings.clone();
        if self.settings.get("mode") < 0.5 {
            key.set("fraction", 0.0);
        }
        if self.built.as_ref() == Some(&key) {
            return;
        }
        let counts = self.settings.get("counts");
        if self.sets.as_ref().map(|(c, _, _)| *c) != Some(counts) {
            let to = match counts as u32 {
                0 => 8000,
                2 => 2500,
                _ => 7000,
            };
            self.sets = Some((counts, BrushStrokeSet::new(noon(8000)).unwrap(), BrushStrokeSet::new(dusk(to)).unwrap()));
            self.morph = None;
        }
        let (_, from, to) = self.sets.clone().unwrap();
        let mut pairing = self.settings.clone();
        for k in ["mode", "fraction", "show", "spread", "sweep", "tips"] {
            pairing.set(k, 0.0);
        }
        if self.morph.as_ref().map(|(p, _)| p) != Some(&pairing) {
            let options = StrokePairingOptions { search_radius: self.settings.get("radius"), color_weight: self.settings.get("colour-weight"), seed: 3 };
            self.morph = Some((pairing, BrushStrokeMorph::pair(&from, &to, options).unwrap()));
        }
```

**See also.** "Draw a large still painting from its checkpoints" (its `build`
keys on everything but "move"); "Rebuild a scene's session when its controls
change" in BLUEPRINTS-Animation-WipesBlendsAndLooks.md for the simpler
arrangement where rebuilding everything is cheap.

### Draw a large still painting from its checkpoints

**When you want this.** A big painting (tens of thousands of strokes) that
paints on and then holds still. Drawing every stroke every frame costs the GPU
a lot at high pixel ratios; checkpoints are copies of the drawn picture taken
at whole numbers of finished strokes, so a frame starts from the nearest one
and draws only the strokes after it - and the frame stays identical, pixel for
pixel.

**The shape.** `with_checkpoints(Some(StrokeCheckpoints { spacing, capacity
}))` on the shape (None turns it off); `checkpoint_refusal()` says why a shape
can never use them. The cache keys on everything drawn below the set, so the
scene draws THREE sessions: the still frame first (with its background), the
painting second, and the text that changes every frame in a session ABOVE the
painting. The shape is built once per change of its settings, never per
frame.

**Code.**

The shape, rebuilt only when a setting that shapes it changed:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/checkpoints.rs
    /// (Re)builds the painting's one shape when a setting that shapes it changed (never per frame:
    /// the cache keys on the shape staying the same).
    fn build(&mut self) {
        let mut key = self.settings.clone();
        key.set("move", 0.0);
        if self.built.as_ref() == Some(&key) {
            return;
        }
        let count = self.settings.get("count") as usize;
        if self.set.as_ref().map(|(n, _)| *n) != Some(count) {
            self.set = Some((count, BrushStrokeSet::new(records(count)).unwrap()));
        }
        let set = self.set.as_ref().unwrap().1.clone();
        let checkpoints = self.settings.on("cache").then(|| StrokeCheckpoints { spacing: self.settings.get("spacing") as usize, capacity: self.settings.get("capacity") as usize });
        let shape = BrushStrokesShape::new(set, BrushStrokesOptions { head_softness: 0.1, ..Default::default() }).unwrap().with_tips(self.tips.clone()).with_checkpoints(checkpoints).unwrap();
        self.refusal = shape.checkpoint_refusal();
        let paint = self.painting.get_layer_mut("Paint").unwrap();
        paint.clear();
        self.painting.draw_brush_strokes(shape);
        self.built = Some(key);
    }
```

The frame in three sessions; "move the painting" lays it into a drifting
target rectangle, which switches the cache off by itself:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/checkpoints.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.build();
        self.seconds = seconds;
        self.size = (width, height);
        // 1. THE STILL FRAME (with its background): never changes, so it never changes the key.
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        // 2. THE PAINTING (checkpointed), in place or in a slowly drifting rectangle.
        let target = self.settings.on("move").then(|| {
            let drift = (seconds * 0.7).sin() as f32 * 24.0;
            RectangleF::new(drift, 0.0, 1280.0, 720.0)
        });
        self.painting.set_time(seconds);
        self.painting.render_with(scene, width, height, &SessionRenderOptions { include_background: false, target, ..Default::default() });
        // 3. WHAT CHANGES EVERY FRAME, drawn ABOVE the painting.
        let fonts = self.now.fonts().clone();
        let started = self.set.as_ref().map_or(0, |(_, s)| s.started_count(seconds));
        let now = self.now.get_layer_mut("Now").unwrap();
        now.clear();
        label(now, &fonts, &format!("t = {seconds:.2} s, strokes started {started}"), 1248.0, 46.0, 15.0, INK, TextAlign::Right);
        self.now.set_time(seconds);
        self.now.render_with(scene, width, height, &SessionRenderOptions { include_background: false, ..Default::default() });
    }
```

What one checkpoint costs at this canvas size, for the read-out:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/checkpoints.rs
        let bytes = StrokeCheckpoints::bytes_at(self.size.0, self.size.1);
```

**Watch for.**
- Off by default: each checkpoint costs 16 bytes per pixel of the renderer's
  targets (`StrokeCheckpoints::bytes_at(width, height)`).
- Refused for anything that moves with the time: boil, flow, an anchor that
  follows an element, colours picked from a picture target or a texture, a
  stroke-level transition.
- Not used while the painting moves or scales on screen, after a resize, or
  while anything BELOW it changes. Things drawn above do not matter.
- The page's third statistics line shows `strokes`, `strokes_restored` and the
  checkpoint hits, bakes and misses. With the cache on, the strokes drawn per
  frame fall to a few thousand while the painting paints on and to none once
  it holds still; the gain shows most at a device pixel ratio of 2.

**See also.** AGENT-README.txt, A STILL PAINTING FROM ITS CHECKPOINTS.

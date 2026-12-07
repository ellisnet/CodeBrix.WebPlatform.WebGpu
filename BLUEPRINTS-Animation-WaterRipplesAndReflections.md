# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: water ripples and reflections

These recipes put water into a drawing session. A `RippleField` is a value -
drops, seeded rain and a swell over a rectangle - that a layer is seen
through with `WaterRefraction`, lit with glints and a caustic net, all as a
function of the time, so pausing freezes it and a seek shows exactly the same
water. A click drops a stone at the scene time of the click, so scrubbing
back removes it and forward brings the same ring back, and the field's CPU
twin lets something float on the water in step with what the GPU draws.

A `WaterReflection` mirrors a layer below a waterline and can share one
field with the refraction on the same layer; the same field serves a painting
of stroke sets whose bank is mirrored in its water. The last recipe takes the
other kind of water: a simulated wave field from the graphics crate, stirred
by the pointer, handed to the animation crate as a texture - lively, but not
something that can be rewound. Reach for this file when a scene needs water,
and when deciding between water that is exact in time and water that reacts.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [See a layer through rippling water that is exact under seeking](#see-a-layer-through-rippling-water-that-is-exact-under-seeking)
- [Drop a stone where the user clicks, at the scene time of the click](#drop-a-stone-where-the-user-clicks-at-the-scene-time-of-the-click)
- [Float something on the water with the field's CPU twin](#float-something-on-the-water-with-the-fields-cpu-twin)
- [Mirror a layer below a waterline and refract the bed on the same layer](#mirror-a-layer-below-a-waterline-and-refract-the-bed-on-the-same-layer)
- [Paint water and its reflection with stroke sets over one ripple field](#paint-water-and-its-reflection-with-stroke-sets-over-one-ripple-field)
- [Refract a layer through a simulated wave field stirred by the pointer](#refract-a-layer-through-a-simulated-wave-field-stirred-by-the-pointer)

## Related blueprints

- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - the stroke sets, direction fields and surface finish the painted pond combines with water
- [BLUEPRINTS-Animation-VectorSceneAndCoverageText.md](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md) - showing the renderer's ripple counters in a scene's read-outs
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - pointer input in the frame's own units and the clock the water follows
- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - the canvas layer below the animation layer that steps the simulated field
- [BLUEPRINTS-LightingAndEffects.md](BLUEPRINTS-LightingAndEffects.md) - water in the Graphics crate's 3D scenes
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Ripple fields that are exact in time

### See a layer through rippling water that is exact under seeking

**Also seen in.** water_reflection.rs, painted_pond.rs

**When you want this.** Water over something - a pool floor, painted water -
with rings from drops, rain and a gentle swell, the picture bending under
them, lit slopes, sun glints and a caustic net, all as a function of the time:
pausing freezes it and a seek shows exactly the same water.

**The shape.** A `RippleField` is a value: a rectangle, `RippleOptions`
(speed, wavelength, decay, height, walls), drops, seeded rain and a swell, each
added with a builder that returns a new field. A `WaterRefraction` over
`WaterSource::Ripples(field)` is set on the layer to be seen through
(`set_refraction`), with optional `WaterGlints` and `CausticLight`. The layer
holds the field by value, so the scene sets the refraction again whenever the
field or a control changes (a `dirty` flag), not every frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
    /// The field the controls and the stones give.
    fn build_field(&self) -> Result<RippleField, String> {
        let s = &self.settings;
        let options = RippleOptions { speed: s.get("speed"), wavelength: s.get("wavelength"), decay: s.get("decay"), height: s.get("height"), walls: s.on("walls"), ..RippleOptions::default() };
        let opening = OPENING.iter().map(|&(u, v, t)| RippleDrop { center: PointF::new(POOL.x + u * POOL.width, POOL.y + v * POOL.height), time: t, strength: 1.0, size: 1.2 }).collect();
        let mut field = RippleField::new(POOL, options)?.with_drops(opening)?.with_drops(self.stones.clone())?;
        if s.get("rain") > 0.0 {
            field = field.with_rain(RippleRain::new(s.get("rain"), 1))?;
        }
        if s.on("swell") {
            field = field.with_swell(RippleSwell::gentle(4, 160.0, 0.6))?;
        }
        Ok(field)
    }

    /// The refraction the controls give, over `field`.
    fn refraction(&self, field: &RippleField) -> WaterRefraction {
        let s = &self.settings;
        WaterRefraction {
            strength: s.get("strength"),
            shading: s.get("shading"),
            light_angle: s.get("light"),
            glints: s.on("glints").then(|| WaterGlints { amount: s.get("glint-amount"), sharpness: s.get("sharpness"), ..WaterGlints::default() }),
            caustics: s.on("caustics").then(|| CausticLight { strength: s.get("caustic-strength"), frequency: s.get("caustic-frequency"), focus: s.get("focus"), ..CausticLight::default() }),
            ..WaterRefraction::new(WaterSource::Ripples(field.clone()))
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.now = seconds;
        if self.dirty {
            self.dirty = false;
            self.error = None;
            match self.build_field() {
                Ok(field) => {
                    let refraction = self.settings.on("water").then(|| self.refraction(&field));
                    if let Err(error) = self.pool.get_layer_mut("Floor").expect("made in new").set_refraction(refraction) {
                        self.error = Some(error);
                    }
                    self.field = Some(field);
                }
                Err(error) => self.error = Some(error),
            }
        }
```

**Watch for.**
- Walls make every drop sound from its mirror images (the first bounce of a
  rectangular pool), so a walled drop costs nine evaluations per pixel.
- At most 256 drops count at a time; the weakest are left out (on the CPU
  too) and counted in `RenderStats::ripples_skipped`.
- Strength 0 with no shading, glints or caustics draws the layer as without
  water, apart from a few anti-aliased edge pixels of the effect group.
- The water's coordinates are the layer's drawing space (calibrated units),
  so one field can serve one layer's refraction and another's reflection.

**See also.** AGENT-README.txt, WATER: THE RIPPLE FIELD, CAUSTICS, REFRACTION
AND REFLECTION.

### Drop a stone where the user clicks, at the scene time of the click

**Also seen in.** water_reflection.rs, painted_pond.rs (the same `pointer_down`)

**When you want this.** Interactive water that stays scrubbable: a click
adds a ring at that place and time, dragging the scene time back before the
click removes it, and forward brings the SAME ring back.

**The shape.** The page hands a primary-button press to the scene shown as a
point of the frame (`DemoScene::pointer_down`). The scene keeps its stones as
`RippleDrop`s, each stamped with the scene time of the last frame, and marks
the field dirty; the next frame rebuilds the field with the stones included. A
push button control does the same at slider coordinates: the page counts a
button's presses as its value, so the scene compares the count with the last
one it saw.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
    fn drop_stone(&mut self, x: f32, y: f32) {
        self.stones.push(RippleDrop { center: PointF::new(x, y), time: self.now, strength: 1.2, size: 1.2 });
        self.dirty = true;
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
    fn pointer_down(&mut self, x: f32, y: f32) -> bool {
        let inside = x >= POOL.x && x <= POOL.right() && y >= POOL.y && y <= POOL.bottom();
        if inside {
            self.drop_stone(x, y);
        }
        inside
    }
```

The buttons ("Drop a stone at x / y", "Clear the stones"), seen as a change of
their press counts:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
    fn apply_settings(&mut self, settings: &Settings) {
        if settings.get("drop") != self.drop_presses {
            self.drop_presses = settings.get("drop");
            let (x, y) = (POOL.x + settings.get("drop-x") * POOL.width, POOL.y + settings.get("drop-y") * POOL.height);
            self.drop_stone(x, y);
        }
        if settings.get("clear") != self.clear_presses {
            self.clear_presses = settings.get("clear");
            self.stones.clear();
        }
        self.settings = settings.clone();
        self.dirty = true;
    }
```

**Watch for.** A stone dropped while paused rings when the clock runs: its
time is the paused scene time.

**See also.** "Hand pointer input to a scene in the frame's own units" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Give a scene its own controls, legend and
read-outs on the page" in BLUEPRINTS-ApplicationAndBuild.md.

### Float something on the water with the field's CPU twin

**When you want this.** A leaf, a boat or a label that rides the water - lifted
and pushed by the rings - and is drawn on top of it (not refracted).

**The shape.** `field.height_at(x, y, t)` and `slope_at(x, y, t)` are the same
arithmetic the GPU evaluates per pixel, so the floating shape agrees with the
drawn water. The scene rebuilds the leaf's polygon each frame on a "Surface"
layer above the refracted "Floor" layer.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
        // The leaf rides the water (the field's CPU twin, the same arithmetic as the GPU's).
        let (lift, (sx, sy)) = self.field.as_ref().map_or((0.0, (0.0, 0.0)), |f| (f.height_at(LEAF.x, LEAF.y, seconds), f.slope_at(LEAF.x, LEAF.y, seconds)));
        let (x, y) = (LEAF.x + sx * 40.0, LEAF.y + sy * 40.0 - lift * 3.0);
        let turn = (sx * 3.0).clamp(-0.6, 0.6);
        let leaf: Vec<PointF> = (0..20)
            .map(|i| {
                let t = i as f32 / 20.0 * std::f32::consts::TAU;
                let (u, v) = (26.0 * t.cos(), 11.0 * t.sin() * (1.0 - 0.4 * t.cos()));
                PointF::new(x + u * turn.cos() - v * turn.sin(), y + u * turn.sin() + v * turn.cos())
            })
            .collect();
        let surface = self.pool.get_layer_mut("Surface").expect("made in new");
        surface.clear();
        surface.add_shape(polygon(&leaf.iter().map(|p| PointF::new(p.x + 5.0, p.y + 7.0)).collect::<Vec<_>>(), Some(Color::from_rgba(10, 30, 50, 90))));
        surface.add_shape(polygon(&leaf, Some(Color::from_rgb(96, 150, 60))));
```

**Watch for.** Each call works out the live drops again (microseconds); keep
positions within a few thousand units of 0 (single precision).

## Reflections and painted water

### Mirror a layer below a waterline and refract the bed on the same layer

**Also seen in.** painted_pond.rs (reflection on the bank layer, refraction on the water layer, one field)

**When you want this.** A bank, a skyline or trees reflected in water below a
waterline - darker and bluer, smeared down a little, fading with distance and
broken up by ripples - with, near the viewer, the bed showing through the
water.

**The shape.** One layer holds the bank picture above the line and a bed
picture below it whose alpha grows towards the viewer. `set_reflection(Some(
WaterReflection { .. }))` mirrors the layer's content below `line` and puts it
UNDER the content; `set_refraction` bends the same layer through the same
ripples. Both ride the layer's one effect group, and when the reflection's
water equals the refraction's source it is evaluated once. The reflection's
water can also be a still height picture (`WaterSource::Picture`, red 128 =
still) or none (a still mirror).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_reflection.rs
    fn rebuild(&mut self) -> Result<(), String> {
        let s = self.settings.clone();
        let mut rain = RippleField::new(WATER, RippleOptions { walls: true, ..RippleOptions::default() })?.with_drops(vec![RippleDrop { center: PointF::new(WATER.x + 0.62 * WATER.width, WATER.y + 0.35 * WATER.height), time: 0.5, strength: 1.0, size: 1.2 }])?.with_drops(self.stones.clone())?;
        if s.get("rain") > 0.0 {
            rain = rain.with_rain(RippleRain::new(s.get("rain"), 3))?;
        }
        let swell = rain.clone().with_swell(RippleSwell::gentle(5, 140.0, 0.5))?;
        let source = match s.get("source") as u32 {
            0 => Some(WaterSource::Ripples(rain.clone())),
            1 => Some(WaterSource::Ripples(swell)),
            2 => Some(WaterSource::Picture { picture: self.heights.clone(), place: WATER, height: 1.5 }),
            _ => None,
        };
        self.once = s.on("refraction") && (s.get("source") as u32) == 0;
        let layer = self.water.get_layer_mut("Scene").expect("made in new");
        layer.clear();
        layer.add_shape(ImageShape::new(self.bank.clone(), BANK, ImageShapeOptions { sampling: ImageSampling::Linear, ..ImageShapeOptions::default() }).unwrap());
        if s.on("bed") {
            layer.add_shape(ImageShape::new(self.bed.clone(), WATER, ImageShapeOptions { sampling: ImageSampling::Linear, ..ImageShapeOptions::default() }).unwrap());
        }
        let reflection = s.on("reflection").then(|| WaterReflection {
            gap: s.get("gap"),
            opacity: s.get("opacity"),
            fade_distance: s.get("fade"),
            tint: Color::from_rgba(40, 70, 90, s.get("tint") as u8),
            streak: s.get("streak"),
            water: source,
            water_strength: s.get("break-up"),
            ..WaterReflection::new(s.get("line"))
        });
        layer.set_reflection(reflection)?;
        let refraction = s.on("refraction").then(|| WaterRefraction { strength: s.get("refraction-strength"), ..WaterRefraction::new(WaterSource::Ripples(rain.clone())) });
        layer.set_refraction(refraction)?;
        self.rain = Some(rain);
        Ok(())
    }
```

The still height picture made in code:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_reflection.rs
/// A still height picture (made in code): soft horizontal bands, a little wavy (red 128 = still).
fn height_picture() -> ImageSource {
    let (w, h) = (128u32, 64u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = (128.0 + 90.0 * ((y as f32 * 0.9 + (x as f32 * 0.15).sin() * 2.0).sin())) as u8;
            rgba.extend_from_slice(&[v, v, v, 255]);
        }
    }
    ImageSource::from_rgba_vec(rgba, w, h).unwrap()
}
```

**Watch for.**
- Nothing of the reflection ever shows ABOVE the line, and nothing past the
  fade distance.
- Only the layer's own content is mirrored (not its glow or shadow, not other
  layers); it is a flat mirror of the layer's 2D picture.

**See also.** AGENT-README.txt, WATER (REFLECTION, HOW IT COMPOSES).

### Paint water and its reflection with stroke sets over one ripple field

**When you want this.** A painted scene with living water: the brushwork of
the far bank mirrored in the water (from the same strokes, no second set),
rain rings read by their light on the painted water, floating parts on top
untouched by the water, the whole painting painting itself on and every frame
a function of time.

**The shape.** Three layers - "Water", "Bank", "Floating" - each with an
underpainting picture (so no gaps show between strokes) and one stroke set
drawn onto it with `set_active_layer` + `draw_brush_strokes`. ONE
`RippleField` over the water is the source of the water layer's refraction and
of the bank layer's reflection. Each record's paint-on time is set from its
position (the bank left to right, the water top to bottom, the floating parts
last) or left `ALWAYS` when painting on is off.

**Code.**

The bank's strokes, laid by a structure field blended with a level field and
timed left to right:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted_pond.rs
fn build(density: f32, paint_on: bool) -> Built {
    let (picture, floating) = pond_pictures();
    let p = PAINTING;
    let line = line_y();
    let area = |r: RectangleF| FormationArea::from_geometry(&PathGeometry::rectangle(r), None).unwrap();
    let scale = if density > 1.5 { 0.72 } else { 1.0 };
    // THE BANK: the picture's structure, a level field where it is weak, small strokes at edges.
    let structure = DirectionField::from_picture(&picture, p, PictureFieldOptions { field_size: Some((96, 54)), smoothing: 2.0 }).unwrap();
    let level = DirectionField::from_guides((24, 14), p, &[DirectionGuide::Fixed { angle: 0.0, center: PointF::new(p.x, p.y), reach: f32::INFINITY, weight: 1.0 }]).unwrap();
    let mut weak = DrawingPlane::new(96, 54).unwrap();
    weak.fill_with(|x, y| 1.0 - structure.strength_at(p.x + (x as f32 + 0.5) * p.width / 96.0, p.y + (y as f32 + 0.5) * p.height / 54.0));
    let field = structure.blend(&level, &weak).unwrap();
    let detail = DetailMap::from_picture_edges(&picture, 2.0).unwrap();
    let bank_rect = RectangleF::new(p.x, p.y, p.width, line - p.y + 3.0);
    let small = StrokeSize { min_detail: 0.35, variation: 0.25, ..StrokeSize::new(8.0 * scale, 3.0 * scale, 4.5 * scale) };
    let options = StrokeLayoutOptions { sizes: vec![StrokeSize { variation: 0.25, ..StrokeSize::new(18.0 * scale, 7.0 * scale, 8.0 * scale) }, small], angle_jitter: 6.0, seed: 11, ..Default::default() };
    let mut bank: Vec<BrushStrokeRecord> = StrokeLayout::fill(&area(bank_rect), &field, Some((&detail, p)), &|x, y| pick(&picture, p, x, y), &options).unwrap().into_iter().flatten().collect();
    timed(&mut bank, paint_on, &|r, j| 0.3 + (r.center.x - p.x) / p.width * 2.5 + j * 0.3);
```

The layers, their underpaintings, the one field, refraction and reflection:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/painted_pond.rs
    fn rebuild(&mut self) -> Result<(), String> {
        let s = self.settings.clone();
        let density = s.get("density");
        let paint_on = s.on("paint-on");
        if self.built.as_ref().map(|b| b.density) != Some(density) || self.built_paint_on != paint_on {
            self.built = Some(build(density, paint_on));
            self.built_paint_on = paint_on;
        }
        let built = self.built.as_ref().expect("just built");
        let tips = if s.on("finish") { self.tips_with_height.clone() } else { self.tips.clone() };
        let boil = s.on("boil").then(|| StrokeBoil { rate: 10.0, ..StrokeBoil::default() });
        let shape = |set: &BrushStrokeSet| BrushStrokesShape::new(set.clone(), BrushStrokesOptions { head_softness: 0.15, boil, ..BrushStrokesOptions::default() }).expect("a set").with_tips(tips.clone());
        let p = PAINTING;
        let line = line_y();
        let (picture, _) = pond_pictures();
        let (w, h) = PICTURE_SIZE;
        // THE UNDERPAINTING under each set (no gaps show): the bank's part of the picture, and the
        // water's own colours.
        let bank_under = ImageShape::new(ImageSource::from_plane_image(&picture).unwrap(), RectangleF::new(p.x, p.y, p.width, line - p.y), ImageShapeOptions { source_rectangle: Some(Rectangle::new(0, 0, w as i32, (h as f32 * POND_LINE) as i32)), sampling: ImageSampling::Linear, ..ImageShapeOptions::default() }).unwrap();
        let mut water_image = DrawingPlaneImage::new(64, 32).unwrap();
        water_image.fill_with(|x, y| {
            let c = pond_water_color(x as f32 / 63.0, y as f32 / 31.0);
            [c[0], c[1], c[2], 1.0]
        });
        let water_under = ImageShape::new(ImageSource::from_plane_image(&water_image).unwrap(), water_area(), ImageShapeOptions { sampling: ImageSampling::Linear, ..ImageShapeOptions::default() }).unwrap();
        // ONE ripple field over the water.
        let mut field = RippleField::new(water_area(), RippleOptions { walls: false, height: s.get("rings"), ..RippleOptions::default() })?.with_drops(self.stones.clone())?;
        if s.get("rain") > 0.0 {
            field = field.with_rain(RippleRain::new(s.get("rain"), 5))?;
        }
        if s.on("swell") {
            field = field.with_swell(RippleSwell::gentle(6, 180.0, 0.35))?;
        }
        let finish = s.on("finish").then(SurfaceFinish::default);
        let water_on = s.on("water");
        {
            let layer = self.painting.get_layer_mut("Water").expect("made in new");
            layer.clear();
            layer.add_shape(water_under);
            layer.set_refraction(water_on.then(|| WaterRefraction { strength: s.get("refraction"), shading: s.get("shading"), light_elevation: 60.0, glints: s.on("glints").then(|| WaterGlints { amount: 1.0, sharpness: 40.0, ..WaterGlints::default() }), ..WaterRefraction::new(WaterSource::Ripples(field.clone())) }))?;
            layer.set_surface_finish(finish)?;
        }
        self.painting.set_active_layer("Water");
        self.painting.draw_brush_strokes(shape(&built.water));
        {
            let layer = self.painting.get_layer_mut("Bank").expect("made in new");
            layer.clear();
            layer.add_shape(bank_under);
            layer.set_reflection(water_on.then(|| WaterReflection { opacity: s.get("reflection"), streak: 4.0, water: Some(WaterSource::Ripples(field.clone())), water_strength: s.get("break-up"), ..WaterReflection::new(line) }))?;
            layer.set_surface_finish(finish)?;
        }
        self.painting.set_active_layer("Bank");
        self.painting.draw_brush_strokes(shape(&built.bank));
        self.painting.get_layer_mut("Floating").expect("made in new").clear();
        self.painting.set_active_layer("Floating");
        self.painting.draw_brush_strokes(shape(&built.floating));
        self.field = Some(field);
        Ok(())
    }
```

**Watch for.**
- Painted water has little contrast to bend, so the sample makes the rings
  read by their light (shading and glints) and a higher ring height.
- The surface finish, when switched on, is set on both water-carrying layers:
  it rides the same effect group as the water.
- A checkpointed painting over water keeps its cache over still water or a
  ripple field, but not over water from a picture target or a texture.

**See also.** "Lay strokes along a direction field from a picture, from noise
or from guides" in BLUEPRINTS-Animation-PaintingWithStrokeSets.md; "See a
layer through rippling water that is exact under
seeking", "Mirror a layer below a waterline and refract the bed on the same
layer".

## Simulated water

### Refract a layer through a simulated wave field stirred by the pointer

**Also seen in.** `samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs` and `water_lake.rs` (the same `WaveField` in a 3D scene)

**When you want this.** Water that reacts to the user - a press drops, a drag
draws a wake, rings bounce off the walls again and again - where an exact
function of time is not needed. It is a SIMULATION: pausing stops it, but it
cannot be rewound.

**The shape.** A canvas layer BELOW the animation layer wraps the device,
creates the graphics crate's `WaveField` on first use and publishes its
surface texture as an `ExternalPicture`. Each frame the scene is shown it sets
a `want` flag; the layer then applies the rain, feeds queued pointer events to
`field.stir` and calls `field.update` with the clock's delta (0 while paused,
never negative). The scene refracts its floor layer through
`WaterSource::Texture { picture, place, height }`, and queues every pointer
event with its point in field units.

**Code.**

The shared state and the layer the page stacks below the animation layer:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/simulated_pond.rs
/// What the field's layer (below the catalogue's) and the scene share.
struct Shared {
    want: Cell<bool>,
    graphics: RefCell<Option<GraphicsContext>>,
    field: RefCell<Option<WaveField>>,
    picture: RefCell<Option<ExternalPicture>>,
    events: RefCell<Vec<(CanvasInput, Option<Vec2>)>>,
    rain: Cell<f32>,
    last_time: Cell<Option<f64>>,
    errors: RefCell<Vec<String>>,
}

thread_local! {
    static SHARED: Rc<Shared> = Rc::new(Shared {
        want: Cell::new(false),
        graphics: RefCell::new(None),
        field: RefCell::new(None),
        picture: RefCell::new(None),
        events: RefCell::new(Vec::new()),
        rain: Cell::new(1.5),
        last_time: Cell::new(None),
        errors: RefCell::new(Vec::new()),
    });
}

fn shared() -> Rc<Shared> {
    SHARED.with(|s| s.clone())
}

/// The canvas layer that steps the field (below the catalogue's layer); it draws nothing on the
/// canvas.
pub fn source_layer() -> RendererHandle {
    RendererHandle::new(FieldLayer { shared: shared() })
}

struct FieldLayer {
    shared: Rc<Shared>,
}

impl CanvasRenderer for FieldLayer {
    fn prepare(&mut self, context: &GpuContext, _target: &CanvasTarget) {
        *self.shared.graphics.borrow_mut() = Some(GraphicsContext::wrap_gpu_context(context));
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        if !self.shared.want.replace(false) {
            self.shared.last_time.set(None);
            return;
        }
        let Some(graphics) = self.shared.graphics.borrow().clone() else { return };
        let mut field_slot = self.shared.field.borrow_mut();
        if field_slot.is_none() {
            let options = WaveFieldOptions { columns: GRID.0, rows: GRID.1, size: Vec2::new(POOL.width / UNITS, POOL.height / UNITS), wave_speed: 1.6, damping: 0.6, edge: WaveEdge::Reflect, steps_per_second: 240.0, max_steps_per_frame: 8, label: Some("simulated pond".to_string()) };
            match graphics.create_wave_field(&options) {
                Ok(field) => {
                    *self.shared.picture.borrow_mut() = Some(ExternalPicture { view: field.surface().view().clone(), size: GRID, encoding: PictureEncoding::Linear });
                    *field_slot = Some(field);
                }
                Err(error) => {
                    self.shared.errors.borrow_mut().push(error.to_string());
                    return;
                }
            }
        }
        let Some(field) = field_slot.as_mut() else { return };
        let rain = self.shared.rain.get();
        field.set_rain((rain > 0.0).then_some(WaveRain { rate: rain, seed: 7, ..WaveRain::default() }));
        for (input, point) in self.shared.events.borrow_mut().drain(..) {
            field.stir(&input, &WaveStir::default(), &|_, _| point);
        }
        // The clock's delta: 0 while paused; a seek back is no step back (a simulation cannot be
        // rewound), a seek forward at most the field's steps per frame.
        let time = frame.info.time;
        let delta = self.shared.last_time.replace(Some(time)).map_or(0.0, |last| (time - last).clamp(0.0, 0.1));
        let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
        if let Err(error) = field.update(&mut graphics_frame, delta) {
            let mut errors = self.shared.errors.borrow_mut();
            if errors.len() < 10 {
                errors.push(error.to_string());
            }
        }
    }
}
```

The scene: asks for the field, and sets the refraction again only when the
settings or the texture's availability changed:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/simulated_pond.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        // The field's layer steps the field from the next frame on, while this scene is shown.
        self.shared.want.set(true);
        self.shared.rain.set(self.settings.get("rain"));
        let picture = self.shared.picture.borrow().clone();
        let state = (self.settings.clone(), picture.is_some());
        if self.applied.as_ref() != Some(&state) {
            let s = &self.settings;
            let refraction = picture.map(|picture| WaterRefraction {
                strength: s.get("strength"),
                glints: s.on("glints").then(WaterGlints::default),
                caustics: s.on("caustics").then(CausticLight::default),
                ..WaterRefraction::new(WaterSource::Texture { picture, place: POOL, height: s.get("height") })
            });
            self.error = self.pool.get_layer_mut("Floor").expect("made in new").set_refraction(refraction).err();
            self.applied = Some(state);
        }
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
        self.pool.set_time(seconds);
        self.pool.render(scene, width, height);
    }
```

Every pointer event goes to the field, mapped from CSS pixels to field units
(None off the water):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/simulated_pond.rs
    fn pointer_input(&mut self, input: &CanvasInput, to_frame: &dyn Fn(f64, f64) -> (f32, f32)) {
        let (x, y) = match input {
            CanvasInput::PointerDown { x, y, .. } | CanvasInput::PointerMove { x, y, .. } | CanvasInput::PointerUp { x, y, .. } => (*x, *y),
            _ => return,
        };
        let (fx, fy) = to_frame(x, y);
        let inside = fx >= POOL.x && fx <= POOL.right() && fy >= POOL.y && fy <= POOL.bottom();
        let point = inside.then(|| Vec2::new((fx - POOL.x) / UNITS, (fy - POOL.y) / UNITS));
        self.shared.events.borrow_mut().push((input.clone(), point));
    }
```

**Watch for.**
- `WaterSource::is_exact_in_time()` is false for `Texture`: a scene fed by a
  simulation cannot be scrubbed back; say so in its legend (the sample's title
  does).
- One `field.update` per frame; it runs outside any pass, before the layers
  that read the texture - hence the layer below.
- The flag is cleared each frame and the last time reset when the scene is
  not shown, so the field does not jump forward when the scene comes back.

**See also.** "See a layer through rippling water that is exact under
seeking" for the scrubbable kind; "Stack source layers below and above the
animation layer on one canvas" in BLUEPRINTS-GpuSetupAndSurfaces.md; "Hand
pointer input to a scene in the frame's own units" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; AGENT-README.txt, WATER (THE WATER SOURCE) and
the graphics crate's WATER (THE WAVE FIELD).

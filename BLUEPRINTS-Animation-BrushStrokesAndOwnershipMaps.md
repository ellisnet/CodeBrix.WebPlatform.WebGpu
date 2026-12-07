# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: brushstrokes and ownership maps

These recipes cover the Animation crate's painterly building blocks one
brushstroke at a time: a tapered, bendable `BrushStrokeShape`, a seeded
layout of strokes that is the same on every load, and strokes that paint on
one after another from their first tip. They then turn geometry into exact
data - a hard-edged mask computed by the pixel-centre rule, and an ownership
map that says which element owns every pixel - and colour that map on the
GPU: once from the elements' own colours, every frame from a changing palette
with only the colour table uploaded, and every frame from the mean colour of
a live picture beneath each stroke, as a mosaic.

The last two recipes work with pixel planes on the CPU: texture that follows
each stroke's own axes, built by plane arithmetic at a small size, and a
painting too costly for one frame, painted as keyframes every second and
dissolved between on the GPU so seeking stays exact. Reach for this file when
you want a few brushstrokes or a painterly look built from regions; for
paintings of tens of thousands of strokes drawn in one GPU draw go to the
stroke-set file.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw a brushstroke](#draw-a-brushstroke)
- [Lay out seeded brushstrokes and give each a distinct colour](#lay-out-seeded-brushstrokes-and-give-each-a-distinct-colour)
- [Paint brushstrokes on one after another](#paint-brushstrokes-on-one-after-another)
- [Export a hard-edged mask and use it as a plane mask](#export-a-hard-edged-mask-and-use-it-as-a-plane-mask)
- [Find which element owns each pixel and colour the map on the GPU](#find-which-element-owns-each-pixel-and-colour-the-map-on-the-gpu)
- [Re-colour an ownership map every frame by uploading only its colour table](#re-colour-an-ownership-map-every-frame-by-uploading-only-its-colour-table)
- [Turn a picture into a brushstroke mosaic with colour pickup](#turn-a-picture-into-a-brushstroke-mosaic-with-colour-pickup)
- [Texture strokes in their own axes with plane arithmetic](#texture-strokes-in-their-own-axes-with-plane-arithmetic)
- [Paint a costly picture every second and dissolve between keyframes](#paint-a-costly-picture-every-second-and-dissolve-between-keyframes)

## Related blueprints

- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - the same painting at scale: stroke records in one instanced GPU draw, planned layouts, live colour and checkpoints
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - seeded randomness, exact CPU noise and the GPU versions of whole-layer passes
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - pictures painted in code and drawn as image shapes, as the mosaic and keyframe recipes do
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - masks drawn from geometry rather than exported as data
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the sessions, layers and scene framework every recipe here builds on
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Single brushstrokes

### Draw a brushstroke

**Also seen in.** ownership.rs, brush_texture.rs, brushwork.rs

**When you want this.** A painterly mark - a tapered, bendable stroke with a
centre, length, width and angle. `session.draw_brush_stroke(cx, cy, length,
width, angle, BrushStrokeShapeOptions {...})` adds one to the active layer;
`BrushStrokeShape::new` makes one to add to a layer directly.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/hard_edges.rs
        self.drawing.set_active_layer("Shapes");
        self.drawing.draw_brush_stroke(56.0, 44.0, 34.0, 11.0, (-23.0 + 29.0 * ping_pong(seconds, 6.0)) as f32, BrushStrokeShapeOptions { bend: 0.08, color: Some(Color::WHITE), ..BrushStrokeShapeOptions::default() }).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ownership.rs
        for (x, y, length, angle, speed, phase) in &self.strokes {
            let drift = (seconds * 0.6 + phase).sin();
            let options = BrushStrokeShapeOptions { bend: (0.12 * drift) as f32, ..BrushStrokeShapeOptions::default() };
            paint.add_shape(BrushStrokeShape::new((x + 30.0 * drift) as f32, (y + 14.0 * (seconds * 0.5 + phase).cos()) as f32, *length as f32, (length * 0.32) as f32, (angle + speed * seconds) as f32, options).unwrap());
        }
```

### Lay out seeded brushstrokes and give each a distinct colour

**When you want this.** A painting needs many strokes placed by a rule that
is the same on every run: jittered rows, each stroke turned along a gentle
flow, painted in a shuffled order. `DrawingRandom::new(seed)` gives
deterministic `uniform`, `normal` and `next_int`, so the layout never changes
between loads.

**The shape.** Two helpers shared by the painterly scenes: one returns a
`Vec<BrushStrokeShape>` for a size, stroke size and seed; one returns clearly
different colours (golden-angle hues) as floats for ownership colouring.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/brushwork.rs
pub fn layout(width: u32, height: u32, size: f32, seed: i64) -> Vec<codebrix_webgpu_animation::shapes::BrushStrokeShape> {
    use codebrix_webgpu_animation::planes::DrawingRandom;
    use codebrix_webgpu_animation::shapes::{BrushStrokeShape, BrushStrokeShapeOptions};
    let flow = |u: f64, v: f64| (0.5 * ((u * 4.0) + (v * 2.5)).sin()) + (0.35 * ((v * 5.0) - (u * 1.5)).cos());
    let mut random = DrawingRandom::new(seed);
    let mut strokes = Vec::new();
    let (s, w, h) = (size as f64, width as f64, height as f64);
    let mut y = -s * 0.2;
    while y < h + (s * 0.3) {
        let mut x = -s * 0.3 + random.uniform(0.0, s * 0.3);
        while x < w + (s * 0.4) {
            let cx = x + random.normal(0.0, s * 0.08);
            let cy = y + random.normal(0.0, s * 0.06);
            let angle = flow(cx / w, cy / h) + random.normal(0.0, 0.12);
            let length = s * random.uniform(0.75, 1.25);
            let width = length * random.uniform(0.28, 0.4);
            let bend = random.normal(0.0, 0.1);
            strokes.push(BrushStrokeShape::new(cx as f32, cy as f32, length as f32, width as f32, (angle * (180.0 / std::f64::consts::PI)) as f32, BrushStrokeShapeOptions { bend: bend as f32, ..BrushStrokeShapeOptions::default() }).unwrap());
            x += s * 0.5;
        }
        y += s * 0.28;
    }
    for i in (1..strokes.len()).rev() {
        let j = random.next_int(i as i32 + 1).unwrap() as usize;
        strokes.swap(i, j);
    }
    strokes
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/brushwork.rs
/// `count` clearly different colours (golden-angle hues, alternating lightness), as floats 0..1.
pub fn distinct_colors(count: usize) -> Vec<[f32; 4]> {
    (0..count)
        .map(|i| {
            let h = (i as f32 * 137.508).rem_euclid(360.0) / 60.0;
            let (s, v) = (0.62, if i % 2 == 0 { 0.95 } else { 0.78 });
            let c = v * s;
            let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
            let (r, g, b) = match h as i32 {
                0 => (c, x, 0.0),
                1 => (x, c, 0.0),
                2 => (0.0, c, x),
                3 => (0.0, x, c),
                4 => (x, 0.0, c),
                _ => (c, 0.0, x),
            };
            let m = v - c;
            [r + m, g + m, b + m, 1.0]
        })
        .collect()
}
```

**Watch for.** The strokes are plain sample code, not library API; the
seeded random is the crate's (`planes::DrawingRandom`).

### Paint brushstrokes on one after another

**When you want this.** A painting appears stroke by stroke, each stroke
painted from its first tip to its end. `stroke.clone().with_progress(p)` cuts
the stroke straight across its axis at `p` (1 is the whole stroke).

**The shape.** The strokes are built once (positions from the seeded layout,
colours picked from a `ColorRamp` across the canvas) and kept in the scene.
Each frame the layer is cleared and every stroke that has started is added at
its eased progress. The layer is masked to the canvas rectangle, because
strokes run past the edges as a painter's do.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/brush_strokes.rs
        // The strokes run past the canvas's edges, as a painter's do: the layer is kept to it.
        session.add_layer("Strokes", INK).set_mask(Some(DrawingMask::inside(PathGeometry::rectangle(RectangleF::new(X, Y, W as f32, H as f32)))));
        let ramp = ColorRamp::from_colors(&[Color::from_rgb(32, 60, 120), Color::from_rgb(60, 130, 170), Color::from_rgb(240, 190, 90), Color::from_rgb(210, 80, 60)]).unwrap();
        let strokes = layout(W, H, 54.0, 7)
            .into_iter()
            .map(|s| {
                let t = (s.center_x() / W as f32).clamp(0.0, 1.0) as f64;
                let options = BrushStrokeShapeOptions { bend: s.bend(), profile: s.profile(), color: Some(ramp.at(t)) };
                BrushStrokeShape::new(X + s.center_x(), Y + s.center_y(), s.length(), s.width(), s.angle(), options).unwrap()
            })
            .collect();
        BrushStrokesScene { session, strokes }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/brush_strokes.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        let layer = self.session.get_layer_mut("Strokes").unwrap();
        layer.clear();
        // The strokes start one after another over six seconds, each painting on over 0.6 s.
        let step = 6.0 / self.strokes.len().max(1) as f64;
        for (i, stroke) in self.strokes.iter().enumerate() {
            let p = Easing::cubic_out(((seconds - 0.3 - i as f64 * step) / 0.6).clamp(0.0, 1.0));
            if p <= 0.0 {
                continue;
            }
            layer.add_shape(stroke.clone().with_progress(p as f32));
        }
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.** A `BrushStrokeShape` per stroke costs CPU work and a draw call
per stroke every frame; for tens of thousands of strokes use a stroke set
(`BrushStrokesShape`, one instanced draw).

**See also.** AGENT-README "PAINTERLY STROKE SETS ON THE GPU".

## Masks and ownership maps from the geometry

### Export a hard-edged mask and use it as a plane mask

**When you want this.** You need a mask as exact data - 0 or 1 per pixel,
the same bits wherever it is computed - for ownership, for masking, or for
tests. `session.export_mask((w, h), MaskMeaning::HardEdged)` computes it from
the geometry on the CPU by the pixel-centre rule; `DrawingMask::from_plane`
uses the resulting plane as a mask stretched over a rectangle.

**The shape.** A tiny drawing session (80 x 60) is rebuilt each frame. Its
hard-edged mask is exported, turned into a plane image (to show it, through
`ImageSource::from_plane_image`), and set as a plane mask on another layer of
the frame session. The small drawing itself is drawn enlarged into a part of
the frame with `render_with` and a target rectangle.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/hard_edges.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.build(seconds);
        self.drawing.set_time(seconds);
        let hard = self.drawing.export_mask((DW, DH), MaskMeaning::HardEdged).unwrap();
        let mut image = DrawingPlaneImage::new(DW, DH).unwrap();
        let values = hard.data().to_vec();
        image.fill_with(|x, y| {
            let v = values[(y * DW + x) as usize];
            [v, v, v, 1.0]
        });
        let picture = ImageSource::from_plane_image(&image).unwrap();
        self.frame.set_time(seconds);
        let mask = self.frame.get_layer_mut("Mask").unwrap();
        mask.clear();
        self.frame.set_active_layer("Mask");
        self.frame.draw_image(&picture, RectangleF::new(PANEL_X[1], PANEL_Y, DW as f32 * ZOOM, DH as f32 * ZOOM), ImageSampling::Nearest).unwrap();
        self.frame.get_layer_mut("Masked").unwrap().set_mask(Some(DrawingMask::from_plane(&hard, RectangleF::new(PANEL_X[2], PANEL_Y, DW as f32 * ZOOM, DH as f32 * ZOOM), false).unwrap()));
        self.frame.render_with_background(scene, width, height);
        let target = part(&self.frame, PANEL_X[0], PANEL_Y, DW as f32 * ZOOM, DH as f32 * ZOOM, width, height);
        self.drawing.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(target), ..Default::default() });
    }
```

**Watch for.**
- The rule: a pixel belongs to a shape when its centre is inside it, under
  the fill rule; a centre on a left or top edge counts, on a right or bottom
  edge it does not, so neighbours never share a pixel.
- `export_mask` refuses the Coverage and VisibleAlpha meanings (they measure
  the drawn frame and are kept for tests); use HardEdged.
- `set_active_layer` chooses which layer `draw_image` and the other
  `draw_*` calls add to.

**See also.** AGENT-README "ANIMATED BRUSH STROKES AND PAINTERLY PLAYBACK"
and "MASKS AND EFFECTS".

### Find which element owns each pixel and colour the map on the GPU

**When you want this.** A painterly look built from regions: every pixel
belongs to the last stroke painted over it, and each region gets one colour,
with dark seams between owners. `export_layer_ownership_map(layer, size)`
gives the map; `fill_unowned()` hands gaps to the nearest owner;
`OwnershipShape` draws the map coloured, with seams, on the GPU.

**The shape.** A separate drawing session at the map's size holds the strokes
(rebuilt each frame as they drift). The map is exported on the CPU; two
`OwnershipShape::from_float_colors` shapes (raw, and filled with seams) are
added to a cleared layer of the frame session. The map also answers questions:
`element_count`, `unowned_count`, `get(x, y)` (negative for nobody),
`get_pixel_count`, `get_bounds`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ownership.rs
        self.drawing.set_time(seconds);
        let map = self.drawing.export_layer_ownership_map("Paint", (MAP_WIDTH, MAP_HEIGHT)).unwrap();
        let filled = map.fill_unowned();
        // THE COLOURING ON THE GPU: each map goes up as a picture of owner numbers with the
        // colours beside it; the renderer colours every pixel and blends the seams in.
        let left = OwnershipShape::from_float_colors(&map, &self.colors, RectangleF::new(PANEL_X[0], PANEL_Y, MAP_WIDTH as f32, MAP_HEIGHT as f32), OwnershipShapeOptions { unowned: Color::from_rgb(26, 28, 40), ..OwnershipShapeOptions::default() }).unwrap();
        let seams = OwnershipShapeOptions { unowned: Color::BLACK, seam_color: Some(Color::from_rgb(14, 16, 26)), seam_strength: 1.8 };
        let right = OwnershipShape::from_float_colors(&filled, &self.colors, RectangleF::new(PANEL_X[1], PANEL_Y, MAP_WIDTH as f32, MAP_HEIGHT as f32), seams).unwrap();
        self.frame.set_time(seconds);
        let maps = self.frame.get_layer_mut("Maps").unwrap();
        maps.clear();
        maps.add_shape(left);
        maps.add_shape(right);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ownership.rs
        let under = PANEL_Y + MAP_HEIGHT as f32 + 30.0;
        let total = (MAP_WIDTH * MAP_HEIGHT) as f64;
        label(readout, &fonts, &format!("{} elements; {} of {} pixels unowned ({:.1} %)", map.element_count(), map.unowned_count(), total as u64, 100.0 * map.unowned_count() as f64 / total), PANEL_X[0], under, 15.0, INK, TextAlign::Left);
        let top = map.get(MAP_WIDTH / 2, MAP_HEIGHT / 2).unwrap();
        let centre = if top < 0 {
            "centre pixel: Nobody".to_string()
        } else {
            let b = map.get_bounds(top as usize).unwrap();
            format!("centre pixel: element {} ({} pixels, bounds {}, {}, {} x {})", top, map.get_pixel_count(top as usize).unwrap(), b.x, b.y, b.width, b.height)
        };
        label(readout, &fonts, &centre, PANEL_X[0], under + 24.0, 14.0, DIM, TextAlign::Left);
```

**Watch for.**
- Re-colouring a whole map on the CPU every frame (`apply_colors`,
  `create_boundary_plane`, `blend_color`) does not fit a 60 fps frame at video
  sizes on one thread; draw it with `OwnershipShape` instead.
- Each new `OwnershipShape` is a new picture and a whole upload. When the map
  stays and only colours change, make the shape once and re-colour it with
  `with_colors` / `with_float_colors` so only the colour table travels.

**See also.** "Re-colour an ownership map every frame by uploading only its
colour table"; "Texture strokes in their own axes with plane arithmetic".

### Re-colour an ownership map every frame by uploading only its colour table

**Also seen in.** AGENT-README.txt "ANIMATED BRUSH STROKES AND PAINTERLY PLAYBACK" (COLOURING IN REAL TIME)

**When you want this.** A painting is divided into regions, each owned by one
element (the last brushstroke painted over each pixel wins), and the regions'
colours change every frame - a cycling palette, a colour-by-time effect. Making
a new picture every frame would upload the whole map each time.

**The shape.** A scratch session at the map's size paints the elements on one
layer; `export_layer_ownership_map("Paint", (w, h))` turns that layer into a
`DrawingOwnershipMap` once. `OwnershipShape::new(&map, &colours, destination,
options)` makes the drawable shape once; every frame
`base.with_colors(&colours)` gives the same map with other colours, sharing
the uploaded picture of owner numbers, so only the colour table goes to the GPU.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ownership_colours.rs
fn make_map(fonts: &FontRegistry) -> DrawingOwnershipMap {
    let mut drawing = create_session(MAP_WIDTH, MAP_HEIGHT, Color::TRANSPARENT, fonts);
    let paint = drawing.add_layer("Paint", Color::WHITE);
    let mut random = DrawingRandom::new(2024);
    for _ in 0..40 {
        let (x, y) = (random.uniform(0.0, MAP_WIDTH as f64) as f32, random.uniform(0.0, MAP_HEIGHT as f64) as f32);
        let length = random.uniform(60.0, 140.0) as f32;
        let angle = random.uniform(0.0, 180.0) as f32;
        let bend = random.uniform(-0.15, 0.15) as f32;
        paint.add_shape(BrushStrokeShape::new(x, y, length, length * 0.32, angle, BrushStrokeShapeOptions { bend, ..BrushStrokeShapeOptions::default() }).unwrap());
    }
    for c in 0..3 {
        paint.add_shape(disc(140.0 + c as f32 * 140.0, 210.0 + (c as f32 - 1.0) * 60.0, 40.0, None));
    }
    drawing.export_layer_ownership_map("Paint", (MAP_WIDTH, MAP_HEIGHT)).unwrap()
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ownership_colours.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        if self.map.is_none() {
            let map = make_map(&self.fonts);
            let base = OwnershipShape::new(&map, &colours_at(map.element_count(), 0.0, 0.0), DESTINATION, OwnershipShapeOptions { unowned: Color::from_rgb(26, 28, 40), ..OwnershipShapeOptions::default() }).unwrap();
            self.map = Some((map, base));
        }
        let (map, base) = self.map.as_ref().unwrap();
        let colours = colours_at(map.element_count(), seconds, self.settings.get("speed"));
        let shape = if self.settings.on("old-way") {
            OwnershipShape::new(map, &colours, DESTINATION, OwnershipShapeOptions { unowned: Color::from_rgb(26, 28, 40), ..OwnershipShapeOptions::default() }).unwrap()
        } else {
            base.with_colors(&colours).unwrap()
        };
        let layer = self.frame.get_layer_mut("Map").unwrap();
        layer.clear();
        layer.add_shape(shape);
        self.frame.set_time(seconds);
        self.frame.render_with_background(scene, width, height);
    }
```

The colours are a pure function of the time, one per element:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ownership_colours.rs
/// The colours at a time: each element's hue walks round the circle, out of step with the others.
pub fn colours_at(count: usize, seconds: f64, speed: f32) -> Vec<Color> {
    (0..count).map(|i| hsv(i as f32 * 0.137 + seconds as f32 * speed * 0.25, 0.65, 0.92)).collect()
}
```

**Watch for.**
- The map is made lazily on the first `render`, not in the constructor, so
  building the catalogue stays cheap.
- `DrawingRandom::new(seed)` gives the same strokes every run - the map is
  reproducible.
- The page's `RenderStats` line shows the difference: with `with_colors`,
  `image_uploads` stays 0 and `color_table_uploads` is 1 per frame;
  `OwnershipShape::new` every frame uploads the whole picture every frame.
- Two colourings of one map in the same frame need two textures (the second is
  uploaded whole once).
- `with_destination(rect)` moves the shape without a new picture.

### Turn a picture into a brushstroke mosaic with colour pickup

**When you want this.** A changing picture should be shown as a painting:
every stroke takes the mean colour of the picture beneath it, every frame.
`DrawingOwnershipMap::get_mean_colors(&picture)` gives one colour per element
(alpha-weighted), ready for an `OwnershipShape`.

**The shape.** In the constructor the stroke layout is exported once to an
ownership map (filled, so every pixel has an owner) and the mosaic is made
once over it with `OwnershipShape::from_float_colors`, so the map's owner
numbers go up to the GPU once. Each frame a `DrawingPlaneImage` is painted per
pixel with `fill_with`, the means are taken, and `with_float_colors` makes the
same shape with the new colours, which uploads only the colour table. The
mosaic and the source picture are drawn side by side. A half-size source needs
no resizing: each map pixel reads the picture pixel beneath it.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_pickup.rs
        let mut strokes = create_session(MAP_WIDTH, MAP_HEIGHT, Color::TRANSPARENT, fonts);
        let layer = strokes.add_layer("Strokes", Color::WHITE);
        for stroke in layout(MAP_WIDTH, MAP_HEIGHT, 46.0, 9) {
            layer.add_shape(stroke);
        }
        let map = strokes.export_layer_ownership_map("Strokes", (MAP_WIDTH, MAP_HEIGHT)).unwrap().fill_unowned();
        let destination = RectangleF::new(PANEL_X[1], PANEL_Y, MAP_WIDTH as f32, MAP_HEIGHT as f32);
        let options = OwnershipShapeOptions { unowned: Color::BLACK, seam_color: Some(Color::from_rgb(20, 16, 30)), seam_strength: 1.3 * 0.7 };
        let mosaic = OwnershipShape::from_float_colors(&map, &map.get_mean_colors(&picture(0.0)), destination, options).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/colour_pickup.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let picture = picture(seconds);
        let means = self.map.get_mean_colors(&picture);
        let place = |x: f32| RectangleF::new(x, PANEL_Y, MAP_WIDTH as f32, MAP_HEIGHT as f32);
        let mosaic = self.mosaic.with_float_colors(&means).unwrap();
        let shown = ImageSource::from_plane_image(&picture).unwrap();
        self.frame.set_time(seconds);
        let panels = self.frame.get_layer_mut("Panels").unwrap();
        panels.clear();
        panels.add_shape(mosaic);
        self.frame.set_active_layer("Panels");
        self.frame.draw_image(&shown, place(PANEL_X[0]), ImageSampling::Linear).unwrap();
        self.frame.render_with_background(scene, width, height);
    }
```

**Watch for.**
- A frame costs the picture and the means on the CPU, not a pass over every
  map pixel: the mosaic and its seams are coloured on the GPU.
- Make the shape once while the map stays the same; a new `OwnershipShape`
  every frame would upload the whole map every frame.

**See also.** "Re-colour an ownership map every frame by uploading only its
colour table"; "Find which element owns each pixel and colour the map on the
GPU".

## Pixel planes and costly pictures

### Texture strokes in their own axes with plane arithmetic

**When you want this.** Bristle ridges across each stroke, a ramp along it,
seams between strokes - texture that turns and bends with each stroke.
`map.fill_by_element(&mut plane, |p| ..., unowned, axes)` gives a closure each
pixel's position in its owner's axes (`across()`, `normalized_along()`,
`element_index()`), and plane images multiply, blend and composite.

**The shape.** CPU calculation at a small size: the ownership map is exported
each frame, planes are filled per element, a flat-colour plane image
(`apply_colors`) is multiplied by them and blended with dark seams from
`create_boundary_plane`. Each stage is shown through
`ImageSource::from_plane_image`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/brush_texture.rs
        self.drawing.set_time(seconds);
        let map = self.drawing.export_layer_ownership_map("Paint", (PW, PH)).unwrap();
        let shift = seconds as f32;
        let phases = self.phases.clone();
        let mut ridges = DrawingPlane::new(PW, PH).unwrap();
        map.fill_by_element(&mut ridges, |p| (1.0 + 0.2 * (p.across() * 1.1 + phases[p.element_index()] as f64 + shift as f64).sin()) as f32, Some(1.0), None).unwrap();
        let mut ramp = DrawingPlane::new(PW, PH).unwrap();
        map.fill_by_element(&mut ramp, |p| (0.8 + 0.25 * p.normalized_along()) as f32, Some(1.0), None).unwrap();
        let mut seams = map.create_boundary_plane(Some(1.1)).unwrap();
        seams.multiply(1.6).clamp(0.0, 1.0).unwrap();
        let mut flat = DrawingPlaneImage::new(PW, PH).unwrap();
        flat.fill_color(PAPER);
        map.apply_colors(&mut flat, &COLORS).unwrap();
        let mut ridged = flat.clone();
        ridged.multiply_plane(&ridges).unwrap();
        let mut ramped = ridged.clone();
        ramped.multiply_plane(&ramp).unwrap();
        let mut finished = ramped.clone();
        seams.multiply(0.8);
        finished.blend_color(Color::from_rgb(24, 22, 40), &seams).unwrap();
        self.frame.set_time(seconds);
        self.frame.get_layer_mut("Panels").unwrap().clear();
        self.frame.set_active_layer("Panels");
        for (i, image) in [flat, ridged, ramped, finished].iter().enumerate() {
            let picture = ImageSource::from_plane_image(image).unwrap();
            self.frame.draw_image(&picture, RectangleF::new(PANEL_X[i], PANEL_Y, PW as f32, PH as f32), ImageSampling::Nearest).unwrap();
        }
        self.frame.render_with_background(scene, width, height);
```

**Watch for.** Plane work is single-threaded CPU arithmetic; whole frames at
video size cost milliseconds to tens of milliseconds per operation. Keep it to
small sizes, or use the GPU versions.

**See also.** AGENT-README "PIXEL PLANES" and "THE GPU VERSIONS".

### Paint a costly picture every second and dissolve between keyframes

**When you want this.** A painting costs more than a frame to make. Paint a
keyframe every interval, cache a few, and make the frames between by
dissolving from keyframe k to k + 1 - on the GPU, so a frame costs no CPU
mixing.

**The shape.** `KeyframePlayer::new(width, height, interval, paint,
KeyframePlayerOptions { cache_capacity, .. })` owns the paint function (which
fills an RGBA buffer and returns `Result`). `keyframe_at(t)` gives k;
`render_frame(k, &mut buffer)` returns keyframe pixels (painting them if not
cached). The scene keeps the `ImageSource`s of keyframes on screen so each is
uploaded once, draws keyframe k and keyframe k + 1 over it at opacity u, and
after recording the frame calls `prefetch(t)` to paint at most one keyframe
ahead.

**Code.**

The paint function, and the player built over three ownership maps:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframe_playback.rs
/// One keyframe: a sky that changes with time, picked up by the keyframe's stroke layout.
fn paint(maps: &[DrawingOwnershipMap], keyframe: i32, seconds: f64, rgba: &mut [u8]) -> Result<(), String> {
    let map = &maps[keyframe.rem_euclid(maps.len() as i32) as usize];
    let mut sky = DrawingPlaneImage::new(W / 2, H / 2)?;
    let (sun_x, sun_y) = (40.0 + 25.0 * seconds, 50.0 + 8.0 * seconds.sin());
    sky.fill_with(|x, y| {
        let (x, y) = (x as f64, y as f64);
        let v = y / (H / 2) as f64;
        let swirl = (x / 17.0 + y / 23.0 + seconds * 0.7).sin();
        let d = ((x - sun_x) * (x - sun_x) + (y - sun_y) * (y - sun_y)).sqrt();
        let sun = (-d / 22.0).exp();
        [(0.1 + 0.25 * v + 0.9 * sun) as f32, (0.18 + 0.12 * swirl + 0.6 * sun) as f32, (0.55 - 0.25 * v + 0.1 * swirl) as f32, 1.0]
    });
    let mut painting = DrawingPlaneImage::new(W, H)?;
    map.apply_colors(&mut painting, &map.get_mean_colors(&sky))?;
    let mut seams = map.create_boundary_plane(Some(0.7))?;
    seams.multiply(0.9).clamp(0.0, 1.0)?;
    painting.blend_color(Color::from_rgb(12, 14, 34), &seams)?;
    painting.to_rgba_into(rgba)
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframe_playback.rs
        let maps: Vec<DrawingOwnershipMap> = (0..3)
            .map(|i| {
                let mut strokes = create_session(W, H, Color::TRANSPARENT, fonts);
                let layer = strokes.add_layer("Strokes", Color::WHITE);
                for stroke in layout(W, H, 40.0 + 6.0 * i as f32, 100 + i as i64) {
                    layer.add_shape(stroke);
                }
                strokes.export_layer_ownership_map("Strokes", (W, H)).unwrap().fill_unowned()
            })
            .collect();
        let player = KeyframePlayer::new(W, H, 1.0, move |k, seconds, rgba| paint(&maps, k, seconds, rgba), KeyframePlayerOptions { cache_capacity: 6, ..KeyframePlayerOptions::default() }).unwrap();
        KeyframePlaybackScene { frame, player, pictures: Vec::new(), buffer: vec![0; (W * H * 4) as usize], fonts: fonts.clone() }
```

Keeping keyframe pictures while they are on screen:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframe_playback.rs
    /// The picture of keyframe k (read through the player - cached, so a copy - and kept while it
    /// is on screen, so it is uploaded to the GPU once).
    fn keyframe_picture(&mut self, k: i32) -> ImageSource {
        if let Some((_, p)) = self.pictures.iter().find(|(n, _)| *n == k) {
            return p.clone();
        }
        self.player.render_frame(k as f64 * 1.0, &mut self.buffer).unwrap();
        let picture = ImageSource::from_rgba(&self.buffer, W, H).unwrap();
        self.pictures.push((k, picture.clone()));
        if self.pictures.len() > 4 {
            self.pictures.remove(0);
        }
        picture
    }
```

The dissolve and the prefetch:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframe_playback.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let seconds = seconds.max(0.0);
        let k = self.player.keyframe_at(seconds).unwrap();
        let u = (seconds - k as f64).clamp(0.0, 1.0) as f32;
        let (a, b) = (self.keyframe_picture(k), self.keyframe_picture(k + 1));
        self.frame.set_time(seconds);
        let frames = self.frame.get_layer_mut("Frames").unwrap();
        frames.clear();
        let place = RectangleF::new(LEFT, PANEL_Y, W as f32, H as f32);
        frames.add_shape(ImageShape::new(a.clone(), place, ImageShapeOptions::default()).unwrap());
        if u > 0.0 {
            let mut over: codebrix_webgpu_animation::shapes::DrawingShape = ImageShape::new(b.clone(), place, ImageShapeOptions::default()).unwrap().into();
            over.set_opacity(u);
            frames.add_shape(over);
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/keyframe_playback.rs
        self.frame.render_with_background(scene, width, height);
        // Paint ahead: at most one keyframe per frame, after this frame is recorded.
        let _ = self.player.prefetch(seconds);
    }
```

**Watch for.**
- A browser frontend has one thread: there is no background painting, so
  `prefetch` after each frame is what keeps the next keyframe ready.
  `paint_count()` and `cached_keyframe_count()` show the work done.
- Seeks stay exact: a keyframe not in the cache is painted when first needed.

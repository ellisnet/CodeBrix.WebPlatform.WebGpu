# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: the VectorScene, crisp text and render statistics

These recipes go below the drawing session to the renderer's own
`VectorScene`, the scene every frame records into: fill rules, strokes with
caps, joins and marching dashes, linear, radial, two-point radial and sweep
gradients with an extend mode, groups with a mix mode, a compose mode, an
opacity or a clip, and image brushes made in code - drawn under the session's
calibration transform beside the session's own shapes in one frame.

They then cover text that has to look right at small sizes: coverage text
drawn from a glyph atlas on whole device pixels for labels and read-outs,
laid-out text drawn straight into the `VectorScene` (clipped, or turned a
quarter turn for an axis title), and what text shows for characters the
registered fonts lack - with the missing characters reported, since the crate
never falls back to a system font. The last recipe reads the renderer's
statistics back into a scene's read-outs. Reach for this file when the
session's shapes do not offer the drawing call you need, when small text
looks rough, or when you want to see what the renderer did in a frame.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw with the low-level VectorScene beside a session's shapes in one scene](#draw-with-the-low-level-vectorscene-beside-a-sessions-shapes-in-one-scene)
- [Stroke with caps, joins, dashes and marching dashes on the VectorScene](#stroke-with-caps-joins-dashes-and-marching-dashes-on-the-vectorscene)
- [Fill with linear, radial, two-point radial and sweep gradients](#fill-with-linear-radial-two-point-radial-and-sweep-gradients)
- [Group draws with a mix mode, a compose mode, an opacity or a clip](#group-draws-with-a-mix-mode-a-compose-mode-an-opacity-or-a-clip)
- [Paint with an image brush made in code, and draw a turning image](#paint-with-an-image-brush-made-in-code-and-draw-a-turning-image)
- [Draw small labels as crisp coverage text](#draw-small-labels-as-crisp-coverage-text)
- [Draw a laid-out text through the VectorScene, clipped or turned a quarter turn](#draw-a-laid-out-text-through-the-vectorscene-clipped-or-turned-a-quarter-turn)
- [Choose what text shows for characters its font lacks, and read what was missing](#choose-what-text-shows-for-characters-its-font-lacks-and-read-what-was-missing)
- [Show the renderer's statistics as a scene's read-outs](#show-the-renderers-statistics-as-a-scenes-read-outs)

## Related blueprints

- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - laying out and revealing text through the session's own text shapes
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - fonts from backend bytes, the scene framework and the page's statistics line
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - gradient fills and effects through the session rather than the VectorScene
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - drawing on the canvas without the Animation crate
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Drawing straight into the VectorScene

### Draw with the low-level VectorScene beside a session's shapes in one scene

**Also seen in.** AGENT-README.txt "THE LOW-LEVEL DOOR: VectorScene"

**When you want this.** Most drawing goes through a `DrawingSession` and its
shapes, but some content needs what the session API does not offer directly:
a fill rule, a kurbo stroke with particular caps and joins, a peniko gradient
with a given extend mode, a group with a mix or compose mode, a clip, an image
brush. The renderer's own scene - the `VectorScene` every frame records into -
takes those calls, and the session's shapes can still be drawn in the same
frame.

**The shape.** The scene keeps a `DrawingSession` for its header, labels and
basic shapes. In `render` it asks the session for its
`calibration_transform(width, height)` - the map from the drawing's calibrated
units to the canvas's pixels - draws its own content straight into the
`VectorScene` under that transform, then lets the session render on top.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let to_canvas = self.session.calibration_transform(width, height);
        self.session.set_time(seconds);
        // Rows 1-3 and 6 with VectorScene calls; the session's basic shapes in row 1.
        self.draw(scene, seconds, to_canvas);
        self.session.render(scene, width, height);
    }
```

Inside `draw`, every cell is placed by composing the calibration transform with
a translation, so the cells can be written in their own small coordinates:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
    fn draw(&self, s: &mut VectorScene, t: f64, to_canvas: Affine) {
        let at = |x: f32, y: f32| to_canvas * Affine::translate((x as f64, y as f64));
        let frame = Stroke::new(1.0);
        let dim = rgba(132, 138, 164, 0.35);
        // Cell frames (thin outlines; no sample point lies on one).
        for row in [0usize, 1, 2, 5] {
            for col in 0..8 {
                let (x, y) = cell(row, col);
                s.stroke(&frame, at(x, y), &dim, None, &RoundedRect::new(0.0, 0.0, CELL_W as f64, CELL_H as f64, 6.0));
            }
        }
        let turn = t * 0.6;
        // Row 1: fill rules.
        let (x, y) = cell(0, 0);
        s.fill(Fill::NonZero, at(x, y), &rgb(230, 90, 80), None, &star(75.0, 44.0, 38.0, turn));
        let (x, y) = cell(0, 1);
        s.fill(Fill::EvenOdd, at(x, y), &rgb(230, 90, 80), None, &star(75.0, 44.0, 38.0, turn));
        let (x, y) = cell(0, 2);
        s.fill(Fill::EvenOdd, at(x, y), &rgb(80, 180, 230), None, &donut(75.0, 42.0, 36.0, 18.0));
        let (x, y) = cell(0, 3);
        s.fill(Fill::NonZero, at(x, y), &rgb(80, 180, 230), None, &donut(75.0, 42.0, 36.0, 18.0));
```

The brushes are peniko brushes; the crate re-exports `peniko` and `kurbo`, so
the application needs no dependency of its own on them:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
use codebrix_webgpu_animation::kurbo::{Affine, BezPath, Cap, Circle, Join, Line, Point, Rect, RoundedRect, Stroke};
use codebrix_webgpu_animation::paths::{PathGeometryBuilder, PathStrokeCap, PathStrokeStyle, PathStrokeStyleOptions};
use codebrix_webgpu_animation::peniko::color::{AlphaColor, Srgb};
use codebrix_webgpu_animation::peniko::{Blob, BlendMode, Brush, ColorStop, Compose, Extend, Fill, Gradient, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality, Mix};
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
fn rgb(r: u8, g: u8, b: u8) -> Brush {
    Brush::Solid(AlphaColor::<Srgb>::new([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]))
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Brush {
    Brush::Solid(AlphaColor::<Srgb>::new([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]))
}
```

**Watch for.**
- What is drawn first is underneath: here the `VectorScene` content goes in
  before `session.render`, so the session's shapes and text sit on top.
- The `VectorScene` calls take canvas pixels: always multiply by the
  calibration transform (or your own scale by `frame.info.pixel_ratio`) or the
  drawing will not follow the canvas size.
- A five-pointed star drawn as one self-crossing contour, and two circles
  wound the same way, are the quickest way to see the difference between
  `Fill::NonZero` and `Fill::EvenOdd`.

**See also.** "Stroke with caps, joins, dashes and marching dashes on the
VectorScene"; "Group draws with a mix mode, a compose mode, an opacity or a
clip"; "Fill with linear, radial, two-point radial and sweep gradients".

### Stroke with caps, joins, dashes and marching dashes on the VectorScene

**Also seen in.** shapes.rs row 1 (a dashed `PathShape` through the session)

**When you want this.** A line needs a particular end cap or corner join, a
dash pattern, or dashes that move along the line over time ("marching ants").

**The shape.** A kurbo `Stroke` carries the width, caps, join, miter limit and
dashes; `VectorScene::stroke` draws any kurbo shape with it. The dash offset is
the second argument of `with_dashes`, so a dash pattern that marches is one
whose offset is a function of the scene time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        // Row 2: strokes - caps, joins, the miter limit's bevel, dashes, thin lines.
        for (col, cap) in [(0, Cap::Butt), (1, Cap::Round), (2, Cap::Square)] {
            let (x, y) = cell(1, col);
            s.stroke(&Stroke::new(16.0).with_caps(cap), at(x, y), &rgb(240, 200, 90), None, &Line::new((30.0, 42.0), (110.0, 42.0)));
            s.stroke(&Stroke::new(1.0), at(x, y), &rgb(60, 60, 70), None, &Line::new((30.0, 42.0), (110.0, 42.0)));
        }
        for (col, join) in [(3, Join::Miter), (4, Join::Round), (5, Join::Bevel)] {
            let (x, y) = cell(1, col);
            let mut v = BezPath::new();
            v.move_to((20.0, 70.0));
            v.line_to((75.0, 20.0));
            v.line_to((130.0, 70.0));
            s.stroke(&Stroke::new(14.0).with_join(join).with_miter_limit(10.0), at(x, y), &rgb(150, 220, 120), None, &v);
        }
        let (x, y) = cell(1, 6);
        s.stroke(&Stroke::new(6.0).with_caps(Cap::Butt).with_dashes(0.0, [20.0, 20.0]), at(x, y), &rgb(240, 140, 200), None, &Line::new((20.0, 20.0), (130.0, 20.0)));
        s.stroke(&Stroke::new(4.0).with_caps(Cap::Round).with_dashes(t * 24.0, [10.0, 6.0]), at(x, y), &rgb(240, 140, 200), None, &Circle::new((75.0, 56.0), 22.0));
        let (x, y) = cell(1, 7);
        for (k, w) in [0.35f64, 0.7, 1.0, 2.0, 4.0].iter().enumerate() {
            let yy = 14.0 + k as f64 * 14.0;
            s.stroke(&Stroke::new(*w), at(x, y), &rgb(230, 230, 240), None, &Line::new((20.0, yy - 6.0), (130.0, yy + 6.0)));
        }
```

The same dashes through the session's own types - a `PathShape` built with
`PathGeometryBuilder` and given a `PathStrokeStyle` with a dash pattern, a fill
colour and a stroke colour:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        let mut builder = PathGeometryBuilder::new();
        builder.move_to(x + 20.0, y + 70.0).cubic_to(PointF::new(x + 40.0, y - 10.0), PointF::new(x + 110.0, y + 90.0), PointF::new(x + 130.0, y + 15.0)).line_to(x + 130.0, y + 70.0).close();
        let style = PathStrokeStyle::new(3.0, PathStrokeStyleOptions { dash_pattern: Some(vec![8.0, 4.0]), cap: PathStrokeCap::Butt, ..Default::default() }).unwrap();
        layer.add_shape(PathShape::with_style(builder.build(), style, Some(INK), Some(Color::from_rgb(70, 130, 220)), None));
```

**Watch for.** A stroke thinner than one device pixel is drawn one pixel wide
at a proportionally lower alpha (the row of 0.35 to 4 unit lines shows this).

### Fill with linear, radial, two-point radial and sweep gradients

**Also seen in.** gradients.rs (the session's `LinearGradientFill` / `RadialGradientFill` on shapes)

**When you want this.** A gradient fill with a particular spread past its
ends (pad, repeat, reflect), a radial gradient whose focus is off-centre, or a
sweep (conic) gradient that turns.

**The shape.** A peniko `Gradient` is made with `new_linear`, `new_radial`,
`new_two_point_radial` or `new_sweep`, given its colour stops, an `Extend`, and
filled into any kurbo shape as `Brush::Gradient`. A small helper adds stops
from (offset, RGB) pairs.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
fn gradient_stops(g: Gradient, colors: &[(f32, [u8; 3])]) -> Gradient {
    let mut g = g;
    for (offset, c) in colors {
        g.stops.0.push(ColorStop::from((*offset, AlphaColor::<Srgb>::new([c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]))));
    }
    g
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        // Row 3: gradients.
        let stops3 = [(0.0, [230, 60, 60]), (0.5, [240, 220, 80]), (1.0, [60, 90, 230])];
        for (col, extend) in [(0, Extend::Pad), (1, Extend::Repeat), (2, Extend::Reflect)] {
            let (x, y) = cell(2, col);
            let g = gradient_stops(Gradient::new_linear((40.0, 0.0), (110.0, 0.0)), &stops3).with_extend(extend);
            s.fill(Fill::NonZero, at(x, y), &Brush::Gradient(g), None, &Rect::new(8.0, 10.0, 142.0, 74.0));
        }
        for (col, extend) in [(3, Extend::Pad), (4, Extend::Repeat), (5, Extend::Reflect)] {
            let (x, y) = cell(2, col);
            let g = gradient_stops(Gradient::new_radial((75.0, 42.0), 25.0), &stops3).with_extend(extend);
            s.fill(Fill::NonZero, at(x, y), &Brush::Gradient(g), None, &Rect::new(8.0, 4.0, 142.0, 80.0));
        }
        let (x, y) = cell(2, 6);
        let g = gradient_stops(Gradient::new_two_point_radial((55.0, 34.0), 4.0, (75.0, 42.0), 38.0), &[(0.0, [255, 255, 255]), (0.4, [120, 200, 255]), (1.0, [20, 30, 90])]);
        s.fill(Fill::NonZero, at(x, y), &Brush::Gradient(g), None, &Circle::new((75.0, 42.0), 38.0));
        let (x, y) = cell(2, 7);
        let a0 = (t * 0.8) as f32;
        // Repeat: the angles before the (turning) start angle wrap round (pad would hold the first
        // colour there).
        let g = gradient_stops(Gradient::new_sweep((75.0, 42.0), a0, a0 + std::f32::consts::TAU), &[(0.0, [230, 60, 60]), (0.33, [240, 220, 80]), (0.66, [60, 200, 120]), (1.0, [230, 60, 60])]).with_extend(Extend::Repeat);
        s.fill(Fill::NonZero, at(x, y), &Brush::Gradient(g), None, &Circle::new((75.0, 42.0), 38.0));
```

**Watch for.** A turning sweep gradient needs `Extend::Repeat`: with pad the
angles before the moving start angle would hold the first colour.

### Group draws with a mix mode, a compose mode, an opacity or a clip

**Also seen in.** AGENT-README.txt "WHAT THE RENDERER DOES AND COSTS"

**When you want this.** Several draws should be blended onto what is below as
one (multiply, screen, difference ...), cut by a compose rule (source-in,
destination-out, xor ...), faded together as one group, or clipped to a shape
(including nested clips and an even-odd clip with a hole).

**The shape.** `push_layer(blend, alpha, transform, shape)` opens a group
bounded by the shape; `push_clip_layer` and `push_clip_layer_with_rule` open a
clip; `pop_layer` closes the innermost one. A compose mode needs an isolated
group around both the destination and the source, so the compose sees only
those two.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        // Row 4: mix modes - a red backdrop, a blue disc in a group with the mode.
        for (k, mix) in MIXES.iter().enumerate() {
            let (x, y) = (LEFT + k as f32 * MIX_STEP, ROWS[3]);
            let place = at(x, y);
            s.fill(Fill::NonZero, place, &rgb(200, 60, 40), None, &Rect::new(0.0, 0.0, 72.0, SMALL_H as f64));
            s.fill(Fill::NonZero, place, &rgb(240, 220, 200), None, &Rect::new(0.0, 0.0, 72.0, 16.0));
            s.push_layer(*mix, 1.0, place, &Rect::new(0.0, 0.0, 72.0, SMALL_H as f64));
            s.fill(Fill::NonZero, place, &rgb(60, 170, 220), None, &Circle::new((36.0, 32.0), 24.0));
            s.fill(Fill::NonZero, place, &rgba(250, 250, 120, 0.8), None, &Circle::new((50.0, 44.0), 10.0));
            s.pop_layer();
        }
        // Row 5: compose modes - a blue disc (destination), then an orange square (source) in a
        // group with the mode, both inside an isolated group.
        for (k, compose) in COMPOSES.iter().enumerate() {
            let (x, y) = (LEFT + k as f32 * COMPOSE_STEP, ROWS[4]);
            let place = at(x, y);
            let area = Rect::new(0.0, 0.0, 82.0, SMALL_H as f64);
            s.push_layer(BlendMode::default(), 1.0, place, &area);
            s.fill(Fill::NonZero, place, &rgb(60, 110, 230), None, &Circle::new((32.0, 26.0), 20.0));
            s.push_layer(*compose, 1.0, place, &area);
            s.fill(Fill::NonZero, place, &rgb(240, 150, 50), None, &Rect::new(36.0, 22.0, 74.0, 56.0));
            s.fill(Fill::NonZero, place, &rgb(240, 150, 50), None, &Rect::new(36.0, 22.0, 37.0, 23.0));
            s.pop_layer();
            s.pop_layer();
        }
        // Row 6: clips, group opacity, images.
        let (x, y) = cell(5, 0);
        s.push_clip_layer(at(x, y), &Rect::new(50.0, 27.0, 100.0, 57.0));
        s.fill(Fill::NonZero, at(x, y), &rgb(230, 120, 60), None, &Circle::new((75.0, 42.0), 40.0));
        s.pop_layer();
        let (x, y) = cell(5, 1);
        s.push_clip_layer(at(x, y), &Circle::new((75.0, 42.0), 30.0));
        for k in 0..8 {
            s.fill(Fill::NonZero, at(x, y), &(if k % 2 == 0 { rgb(240, 240, 240) } else { rgb(120, 80, 200) }), None, &Rect::new(10.0 + k as f64 * 16.0, 0.0, 26.0 + k as f64 * 16.0, 84.0));
        }
        s.pop_layer();
        let (x, y) = cell(5, 2);
        s.push_clip_layer(at(x, y), &Rect::new(30.0, 10.0, 120.0, 60.0));
        s.push_clip_layer(at(x, y), &Circle::new((75.0, 50.0), 34.0));
        s.fill(Fill::NonZero, at(x, y), &rgb(90, 200, 160), None, &Rect::new(0.0, 0.0, 150.0, 84.0));
        s.pop_layer();
        s.pop_layer();
        let (x, y) = cell(5, 3);
        s.push_clip_layer_with_rule(Fill::EvenOdd, at(x, y), &donut(75.0, 42.0, 36.0, 18.0));
        s.fill(Fill::NonZero, at(x, y), &Brush::Gradient(gradient_stops(Gradient::new_linear((0.0, 0.0), (150.0, 0.0)), &stops3)), None, &Rect::new(0.0, 0.0, 150.0, 84.0));
        s.pop_layer();
        let (x, y) = cell(5, 4);
        s.push_layer(BlendMode::default(), 0.5, at(x, y), &Rect::new(0.0, 0.0, CELL_W as f64, CELL_H as f64));
        s.fill(Fill::NonZero, at(x, y), &rgb(230, 70, 70), None, &Circle::new((60.0, 42.0), 28.0));
        s.fill(Fill::NonZero, at(x, y), &rgb(70, 110, 230), None, &Circle::new((90.0, 42.0), 28.0));
        s.pop_layer();
        let (x, y) = cell(5, 5);
        s.fill(Fill::NonZero, at(x, y), &rgba(230, 70, 70, 0.5), None, &Circle::new((60.0, 42.0), 28.0));
        s.fill(Fill::NonZero, at(x, y), &rgba(70, 110, 230, 0.5), None, &Circle::new((90.0, 42.0), 28.0));
```

**Watch for.**
- A group at 50% and two shapes each at 50% are not the same: in the group the
  overlap is half covered once; with two translucent shapes the overlap is
  covered twice. The last two cells put them side by side.
- Cost: a group with normal blending and full alpha costs nothing; a group of
  one draw folds its alpha into that draw; a group with a mix mode copies the
  target below it first, so use mix modes on a few groups, not hundreds.
- Mix modes blend sRGB-encoded values; normal blending happens in linear light,
  so translucent overlaps look a little lighter than sRGB arithmetic gives.

### Paint with an image brush made in code, and draw a turning image

**Also seen in.** images.rs and pictures.rs (pictures from the backend through the session's own picture types)

**When you want this.** A small texture made by the program - a checker, a
ramp, a pattern - used either as the paint of a shape (tiled) or drawn as an
image that moves and turns, with no file and no backend round trip.

**The shape.** `make_image` fills a straight-alpha RGBA buffer pixel by pixel
and wraps it in a peniko `ImageData`. An `ImageBrush` adds the extend mode and
sampling quality. The brush is made once, in the scene's constructor; each frame
it is used as `Brush::Image` in a fill (with a brush transform) or drawn with
`draw_image` under a transform that turns with time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
fn make_image(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> ImageData {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            data.extend_from_slice(&pixel(x, y));
        }
    }
    ImageData { data: Blob::from(data), format: ImageFormat::Rgba8, alpha_type: ImageAlphaType::Alpha, width, height }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        let checker = ImageBrush::new(make_image(16, 16, |x, y| if (x / 8 + y / 8) % 2 == 0 { [240, 240, 240, 255] } else { [40, 120, 200, 255] })).with_extend(Extend::Repeat).with_quality(ImageQuality::Low);
        let picture = ImageBrush::new(make_image(32, 32, |x, y| [(x * 8) as u8, (y * 8) as u8, 160, 255])).with_quality(ImageQuality::Medium);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        let (x, y) = cell(5, 6);
        s.fill(Fill::NonZero, at(x, y), &Brush::Image(self.checker.clone()), Some(Affine::scale(1.5)), &RoundedRect::new(10.0, 8.0, 140.0, 76.0, 12.0));
        let (x, y) = cell(5, 7);
        s.draw_image(&self.picture, at(x, y) * Affine::translate((75.0, 42.0)) * Affine::rotate(t * 0.5) * Affine::scale(1.6) * Affine::translate((-16.0, -16.0)));
```

**Watch for.** Make the brush once and clone it per frame: pictures are
uploaded to the GPU once and swept by the renderer's byte budget, so building a
new `ImageData` every frame would upload every frame. `ImageQuality::Low` keeps
the checker's squares hard-edged when it is scaled up.

## Text the renderer draws crisply and honestly

### Draw small labels as crisp coverage text

**Also seen in.** on_page.rs (coverage text over the page through a transparent canvas)

**When you want this.** Small, upright text that does not change size - axis
and tick labels, legends, read-outs, captions - looks thinner and rougher as
filled outlines than a browser's text does. Coverage text draws each glyph as
a mask from a glyph atlas on whole device pixels, with a browser's edge weight.

**The shape.** Set `rendering: TextRendering::COVERAGE` in `TextShapeOptions`
(the default is `TextRendering::Outlines`). Nothing else changes: the text
keeps its place in draw order, is cut by clips and composited with its groups.
The scene builds its text once in its constructor; a helper picks outlines or
coverage so the two can be compared side by side.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
fn text(fonts: &FontRegistry, s: &str, x: f32, y: f32, size: f32, color: Color, coverage: bool) -> TextShape {
    let rendering = if coverage { TextRendering::COVERAGE } else { TextRendering::Outlines };
    TextShape::new(s, x, y, size, fonts, TextShapeOptions { color: Some(color), rendering, ..TextShapeOptions::default() }).unwrap()
}
```

A label in a filled box with its own outline, and a label crossed by thin
gridlines: the fill under each label is what the coverage text blends against,
and the outline and lines that only cross it are passed over:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
        // A label in a filled box with its own outline, and a label crossed by gridlines (white and
        // dark panels): the fill under each holds the label; the outline and the lines only cross it.
        for i in 0..2 {
            let x0 = PANELS[i];
            let (bx, by, bw, bh) = BOX;
            layer.add_shape(RectangleShape::new(x0 + bx, by, bw, bh, RectangleShapeOptions { stroke_thickness: 1.0, color: Some(BOX_FILLS[i]), is_filled: true, ..Default::default() }).unwrap());
            layer.add_shape(RectangleShape::new(x0 + bx, by, bw, bh, RectangleShapeOptions { stroke_thickness: 1.0, color: Some(BOX_OUTLINES[i]), is_filled: false, ..Default::default() }).unwrap());
            layer.add_shape(text(fonts, "Boxed HILT 1247 EFZ", x0 + bx + 10.0, BOX_BASELINE, 14.0, CHECKED[i], true));
            let line = |x1: f32, y1: f32, x2: f32, y2: f32| LineShape::new(x1, y1, x2, y2, LineShapeOptions { stroke_thickness: 1.0, color: Some(GRID_COLORS[i]) }).unwrap();
            layer.add_shape(line(x0 + 12.0, GRID_Y, x0 + 312.0, GRID_Y));
            for gx in GRID_XS {
                layer.add_shape(line(x0 + gx, GRID_Y - 20.0, x0 + gx, GRID_Y + 12.0));
            }
            layer.add_shape(text(fonts, CROSSED_TEXT, x0 + 22.0, GRID_BASELINE, 14.0, CHECKED[i], true));
        }
```

Over the page itself, through a transparent canvas, coverage text needs no
help at all - plain coverage is already the browser's blend over any page
colour:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/on_page.rs
    for (i, x) in PATCHES_X.iter().enumerate() {
        let c = PATCH_TEXT_COLORS[i];
        let coverage = |color: Color| TextShapeOptions { color: Some(color), rendering: TextRendering::COVERAGE, ..TextShapeOptions::default() };
        layer.add_shape(TextShape::new("HILT 1247", x + 8.0, PATCH_Y + 26.4, 14.0, &fonts, coverage(c)).unwrap());
        layer.add_shape(TextShape::new("HIL", x + 8.0, PATCH_Y + 66.4, 24.0, &fonts, coverage(c)).unwrap());
        layer.add_shape(TextShape::new("HIL", x + 66.0, PATCH_Y + 66.4, 24.0, &fonts, coverage(Color::from_rgba(c.r, c.g, c.b, 128))).unwrap());
    }
```

**Watch for.**
- Keep outlines for large titles, text that turns or scales over time, and
  gradient-filled text. Text whose size changes every frame makes new atlas
  glyphs every frame.
- Coverage text falls back to outlines by itself (counted in
  `RenderStats::coverage_fallbacks`) under a transform that is not a uniform
  scale with a quarter turn and a move (another angle, a skew, an uneven
  scale, a mirror); for a glyph whose em size in device pixels is above
  `COVERAGE_TEXT_MAX_SIZE` or larger than an atlas page; for a gradient or
  picture fill; under a session paint look (line or flat drawing); inside a
  mask (a destination-in or -out group); and for an outlined or merged text
  block. Quarter turns (90, 180, 270 degrees) stay coverage text.
- Over something drawn in the same layer (a box, a panel) the default
  `CoverageBackground::Auto` finds the solid fill that holds the whole text and
  corrects for it; never pass the page's colour as the background behind a
  transparent canvas - there plain coverage is exact.

**See also.** "Draw a laid-out text through the VectorScene, clipped or turned
a quarter turn"; "Show the renderer's statistics as a scene's read-outs";
AGENT-README.txt "COVERAGE TEXT".

### Draw a laid-out text through the VectorScene, clipped or turned a quarter turn

**Also seen in.** AGENT-README.txt "COVERAGE TEXT" (THE LOW-LEVEL DOOR)

**When you want this.** Text drawn by code that works on the `VectorScene`
directly - a plot's turned y-axis title, a label cut by a clip - without making
a session shape.

**The shape.** `TextLayoutEngine::layout(&fonts, text, size, None, None)`
lays out the text (its own units, top-left origin, y down). The scene draws it
with `draw_text_layout(&layout, transform, colour, rendering)`, where the
transform maps the layout's units to canvas pixels - here the session's
calibration transform, a translation to put the first line's baseline on the
wanted baseline, and for the axis title a rotation of minus a quarter turn.
The colour is a peniko colour.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
        // Through the door, in the frame's units under the calibration: a clipped label and a
        // label turned a quarter turn (counter-clockwise, as a plot's y-axis title).
        let frame = self.session.calibration_transform(width, height);
        let ink = |c: Color| codebrix_webgpu_animation::peniko::Color::from_rgba8(c.r, c.g, c.b, c.a);
        if let Ok(layout) = TextLayoutEngine::layout(&self.fonts, "CLIPPED HILT 1247", 14.0, None, None) {
            let baseline = layout.lines().first().map_or(0.0, |l| l.baseline()) as f64;
            scene.push_clip_layer(frame, &Rect::new(PANELS[2] as f64, PANEL_TOP as f64, CLIP_RIGHT as f64, PANEL_BOTTOM as f64));
            scene.draw_text_layout(&layout, frame * Affine::translate(((PANELS[2] + 12.0 + COLUMN) as f64 - 60.0, CLIP_BASELINE as f64 - baseline)), ink(CHECKED[2]), TextRendering::COVERAGE);
            scene.pop_layer();
        }
        if let Ok(layout) = TextLayoutEngine::layout(&self.fonts, "Turned axis title", 14.0, None, None) {
            let turned = frame * Affine::translate((TURNED_AT.0 as f64, TURNED_AT.1 as f64)) * Affine::rotate(-std::f64::consts::FRAC_PI_2);
            scene.draw_text_layout(&layout, turned, ink(CHECKED[1]), TextRendering::COVERAGE);
        }
    }
```

**Watch for.**
- A layout's origin is its top-left, not its baseline: subtract the first
  line's `baseline()` to place it on a baseline.
- Quarter turns (90, 180, 270 degrees) stay coverage text; other angles fall
  back to outlines.
- The transform must carry the device scale; the calibration transform does,
  for a drawing in calibrated units.

### Choose what text shows for characters its font lacks, and read what was missing

**Also seen in.** AGENT-README.txt "TEXT: FONTS FROM BYTES, NEVER FROM THE SYSTEM" (CHARACTERS THE FONT LACKS)

**When you want this.** Text comes from users or data and may hold characters
the registered fonts do not have - a CJK character, an emoji, a symbol. The
crate never falls back to a system font or another registered font, so the
application decides how such a character looks, and can find out which
characters were missing to log or report them.

**The shape.** `TextShapeOptions::missing_characters` takes a
`MissingCharacterMode`: `ShowTofu` (the default - always a visible box),
`FontDefault` (whatever the font's own `.notdef` glyph is, ink or not) or
`Blank` (an empty advance). `family_name` picks which registered font draws
the text. Whatever the mode, the shape reports what was missing through
`missing_characters()` (each with its character and UTF-8 byte offset) and
marks the clusters with `is_missing`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/missing.rs
const MODES: [(MissingCharacterMode, &str); 3] = [(MissingCharacterMode::ShowTofu, "ShowTofu (the default)"), (MissingCharacterMode::FontDefault, "FontDefault"), (MissingCharacterMode::Blank, "Blank")];
const FAMILIES: [&str; 2] = ["Roboto", "Open Sans"];
const STRINGS: [&str; 3] = ["Tea 日 time", "Cake 🎂 day", "Snow ☃ man"];
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/missing.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let fonts = self.fonts.clone();
        let text = STRINGS[((seconds / 2.5) as usize) % STRINGS.len()];
        let layer = self.session.get_layer_mut("Lines").unwrap();
        layer.clear();
        self.lines.clear();
        for (row, family) in FAMILIES.iter().enumerate() {
            for (col, (mode, _)) in MODES.iter().enumerate() {
                let x = COLUMNS[col];
                let y = BASELINES[row];
                let shape = TextShape::new(text, x, y, SIZE, &fonts, TextShapeOptions { color: Some(INK), family_name: Some(family.to_string()), missing_characters: *mode, ..TextShapeOptions::default() }).unwrap();
                // A marker runs under the line.
                let run = ((seconds % 2.5) / 2.5) as f32;
                let mx = x + run * shape.width();
                layer.add_shape(LineShape::new(x, y + 14.0, x + shape.width(), y + 14.0, LineShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 120)) }).unwrap());
                layer.add_shape(LineShape::new(mx - 10.0, y + 14.0, mx + 10.0, y + 14.0, LineShapeOptions { stroke_thickness: 3.0, color: Some(ACCENT) }).unwrap());
                let report: Vec<String> = shape.missing_characters().iter().map(|m| format!("'{}' U+{:04X} at byte {}", m.character, m.character as u32, m.text_index)).collect();
                let report = if report.is_empty() { "nothing missing".to_string() } else { format!("missing: {}", report.join(", ")) };
                label(layer, &fonts, &report, x, y + 40.0, 13.0, ACCENT, TextAlign::Left);
                layer.add_shape(shape.clone());
                self.lines.push(shape);
            }
        }
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

A shape's clusters also say where each missing character sits, which is how
the scene places a check box over the first one - ink expected or not,
depending on the mode and the font:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/missing.rs
            let w = cluster.advance;
            let h = SIZE * 0.7;
            let (x, y) = (shape.left() + cluster.x, shape.y() - h);
            points.push(SamplePoint { name, x, y, expect: if expected[row][col] { Expect::InkInBox(w, h) } else { Expect::NoInkInBox(w, h) } });
```

**Watch for.**
- `ShowTofu` always shows a box: where the font's `.notdef` has ink (Roboto's
  is a box) that glyph is drawn; where it has none (Open Sans's), the crate
  draws a hollow box in its advance. `FontDefault` with Open Sans therefore
  shows nothing.
- The advance stays sensible in every mode (the `.notdef`'s own, else the
  space's, else half an em), so the rest of the line does not collapse.
- `text_index` is a UTF-8 byte offset into the Rust string.
- To check a string before making a shape, the registry has
  `get_missing_characters(text, family)`.
- Re-making the text shapes every frame (here, because the string changes) is
  fine: `get_layer_mut(name)` then `clear()` and add again.

**See also.** "Register fonts from backend bytes in one FontRegistry" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md.

## Seeing what the renderer did

### Show the renderer's statistics as a scene's read-outs

**Also seen in.** water_reflection.rs, painted_pond.rs (ripple counters through the same hook); page.rs (the whole `RenderStats` line under the canvas)

**When you want this.** A scene wants to show how the renderer is doing on
what it draws - glyphs rasterised, atlas pages, uploads, fallbacks - or to
count how many still frames in a row cost nothing.

**The shape.** After every frame the page hands the layer's `RenderStats` to
the scene through `DemoScene::see_stats`; the scene keeps a copy (and any
counters of its own) and returns `Readout`s from `readouts()`, which the page
shows as "label: value" with the value in an element whose id is
`<scene>-<key>`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
    fn see_stats(&mut self, stats: &RenderStats) {
        if stats.glyphs_rasterized == 0 && stats.coverage_glyphs > 0 {
            self.stills += 1;
        } else {
            self.stills = 0;
        }
        self.stats = *stats;
    }

    fn readouts(&self) -> Vec<Readout> {
        let s = &self.stats;
        vec![
            Readout::new("glyphs", "Coverage glyphs drawn / runs drawn as outlines instead", format!("{} / {}", s.coverage_glyphs, s.coverage_fallbacks)),
            Readout::new("rasterized", "Glyphs rasterised in the last frame", s.glyphs_rasterized),
            Readout::new("still-frames", "Frames in a row that rasterised nothing", self.stills),
            Readout::new("atlas", "Atlas pages / bytes", format!("{} / {}", s.glyph_atlas_pages, s.glyph_atlas_bytes)),
            Readout::new("uploads", "Atlas bytes uploaded in the last frame", s.glyph_upload_bytes),
        ]
    }
```

A water scene uses the same hook for the renderer's ripple counters - how
many ripples it evaluated and skipped - and sets them beside the field's own
figures (`live_drops`, `drop_life`), the CPU twin's height and slope at a
point, and any refusal:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/water_ripples.rs
    fn see_stats(&mut self, stats: &RenderStats) {
        self.stats = *stats;
    }

    fn readouts(&self) -> Vec<Readout> {
        let live = self.field.as_ref().map_or(0, |f| f.live_drops(self.now).len());
        let (lift, (sx, sy)) = self.field.as_ref().map_or((0.0, (0.0, 0.0)), |f| (f.height_at(LEAF.x, LEAF.y, self.now), f.slope_at(LEAF.x, LEAF.y, self.now)));
        let stones = if self.stones.is_empty() {
            "none".to_string()
        } else {
            self.stones.iter().map(|d| format!("({:.0}, {:.0}) at {:.2} s", d.center.x, d.center.y, d.time)).collect::<Vec<_>>().join(", ")
        };
        vec![
            Readout::new("time-exact", "Scene time (exact)", self.now),
            Readout::new("live-drops", "Live drops now (RippleField::live_drops)", live),
            Readout::new("ripples-now", "Ripples evaluated / skipped by the renderer in the last frame", format!("{} / {}", self.stats.ripples_evaluated, self.stats.ripples_skipped)),
            Readout::new("stones", "Stones dropped (click or button)", stones),
            Readout::new("leaf", "The leaf's water (CPU twin): height, slope", format!("{lift:.4}, ({sx:.4}, {sy:.4})")),
            Readout::new("drop-life", "A ring lasts (s)", self.field.as_ref().map_or("-".to_string(), |f| trim(f.drop_life() as f32))),
            Readout::new("water-errors", "Water refused", self.error.clone().unwrap_or_else(|| "no".to_string())),
        ]
    }
```

**Watch for.** A still scene of coverage text rasterises no glyphs after its
first frame; the "still frames" count (frames in a row with coverage glyphs
drawn and none rasterised) keeps growing.

**See also.** "Show the renderer's statistics and a smoothed frame cost" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md for the whole statistics line
under the canvas; "Give a scene its own controls, legend and read-outs on the
page" in BLUEPRINTS-ApplicationAndBuild.md.

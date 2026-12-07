# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: pictures and sprites

These recipes cover pictures in the Animation crate: where a picture is
decoded - on the backend and sent in the package's picture-pixels form, or
from a PNG or JPEG file in the browser - pictures painted in code from
straight RGBA bytes or coloured from a colour ramp, and a look computed per
pixel at a small size on the CPU and stretched over its panel by the GPU.
They then draw pictures sharp with nearest sampling, animate a picture's
transform, opacity and tint with tracks, zoom and pan through a picture's
source rectangle with a shape rebuilt from the time, and cut sprite sheets
that play by the session's time as a loop, a ping-pong or once and held.

Reach for this file when an animation shows bitmaps rather than vectors, when
you are deciding which side of the application decodes a picture, or when a
flip-book animation must seek and pause with everything else.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Turn the backend's picture-pixels form into an ImageSource](#turn-the-backends-picture-pixels-form-into-an-imagesource)
- [Draw one picture three ways: backend pixels, a PNG file and a JPEG file](#draw-one-picture-three-ways-backend-pixels-a-png-file-and-a-jpeg-file)
- [Paint a picture in code and make it an ImageSource](#paint-a-picture-in-code-and-make-it-an-imagesource)
- [Colour a generated picture with a colour ramp](#colour-a-generated-picture-with-a-colour-ramp)
- [Fill a picture per pixel on the CPU and let the GPU stretch it](#fill-a-picture-per-pixel-on-the-cpu-and-let-the-gpu-stretch-it)
- [Draw pixel art sharp with nearest sampling](#draw-pixel-art-sharp-with-nearest-sampling)
- [Animate a picture's transform, opacity and tint with tracks](#animate-a-pictures-transform-opacity-and-tint-with-tracks)
- [Rebuild a shape every frame with AnimatedShape](#rebuild-a-shape-every-frame-with-animatedshape)
- [Cut a sprite sheet and play it by time](#cut-a-sprite-sheet-and-play-it-by-time)
- [Mark a sprite's current frame with an animated shape](#mark-a-sprites-current-frame-with-an-animated-shape)

## Related blueprints

- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the tracks and AnimatedShape closures the pictures are animated with
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - colour ramps, and the GPU passes that replace per-pixel CPU work on drawn content
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - pictures clipped to a panel and used as a moving matte
- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - the backend side that decodes pictures and serves the files
- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - source pictures made in code once per page and painted with brushstrokes
- [BLUEPRINTS-Animation-SvgAndLottie.md](BLUEPRINTS-Animation-SvgAndLottie.md) - elements made afresh for each moment, and the pictures a Lottie image layer names
- [BLUEPRINTS-Animation-VectorSceneAndCoverageText.md](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md) - image brushes and turning images on the VectorScene
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Getting a picture

### Turn the backend's picture-pixels form into an ImageSource

**Also seen in.** lottie_images.rs (the badge of a Lottie image layer, sent the
same way)

**When you want this.** A picture is in a format the browser-side crate does
not read (anything but PNG and JPEG), or you want the backend to do the
decoding. The backend decodes it and writes the Animation package's
picture-pixels form; the frontend turns those bytes straight into a picture.

**The shape.** On the backend, the Animation package's .NET writer
(`PicturePixelsWriter.Write(rgba, width, height)`) writes the form - "CBPX", a
major and a minor version, width, height, then straight RGBA - and a
`[WireFile]` action serves it. The frontend fetches it with the generated
`<name>_bytes` call and calls `ImageSource::from_picture_pixels`. The sample
wraps that one call in a named helper so start-up code reads plainly.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
/// Reads the picture-pixels form (the Animation package's: "CBPX", versions, width, height, RGBA) into a picture.
pub fn from_pixel_form(bytes: &[u8]) -> Result<ImageSource, String> {
    // The Animation package's picture-pixels form (written by PicturePixelsWriter on the backend).
    ImageSource::from_picture_pixels(bytes)
}
```

**Watch for.**
- The crate reads only PNG and JPEG files itself (`ImageSource::from_png`,
  `ImageSource::from_jpeg`); for any other format, decode on the backend and
  send this form.
- The .NET side of the package has no imaging dependency: the backend decodes
  with its own library and only writes the pixels.

**See also.** AGENT-README "PICTURES AND SPRITES: DECODED PIXELS, THE
PICTURE-PIXELS FORM, OR PNG AND JPEG FILES".

### Draw one picture three ways: backend pixels, a PNG file and a JPEG file

**When you want this.** You need to decide where a picture is decoded. The
"images" scene draws the same colour map side by side from the three supplies
the crate accepts, so you can see they agree: pixels the backend decoded, the
PNG file decoded in the browser, and a JPEG file decoded in the browser.

**The shape.** The three `ImageSource`s are held in thread-local slots (see
"Hold resources fetched once at start-up where every scene can reach them" in
BLUEPRINTS-ApplicationAndBuild.md).
The scene draws each one through an `ImageShape` with a source rectangle (the
picture's top-left quarter, in the picture's own pixels) and nearest sampling,
with an outline rectangle round each.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/images.rs
        // The backend's picture (a 512 x 512 colour map), its top-left quarter drawn nearest: on the
        // left as pixels the backend decoded (the picture-pixels form), in the middle as the PNG FILE
        // itself, served by the backend and decoded by the crate (ImageSource::from_png), on the right
        // as a JPEG FILE the backend made from it, decoded by the crate (ImageSource::from_jpeg).
        let quarter = ImageShapeOptions { source_rectangle: Some(Rectangle::new(0, 0, 256, 256)), ..nearest };
        for (x, picture) in [(318.0, backend_picture()), (376.0, backend_png_picture()), (434.0, backend_jpeg_picture())] {
            session.draw_shape(ImageShape::new(picture, RectangleF::new(x, 533.0, 54.0, 54.0), quarter).unwrap());
            session.draw_shape(outline_rect(x, 533.0, 54.0, 54.0, 1.0, Some(DIM), 0.0));
        }
```

**Watch for.**
- `ImageShape` stretches the picture (or the source rectangle) into the
  destination; there are no fit or alignment modes, so give a destination of
  the picture's aspect to keep it.
- JPEG decoding does not apply the EXIF orientation, and neither decoder
  applies an ICC profile: values are taken as sRGB.

### Paint a picture in code and make it an ImageSource

**When you want this.** A picture is generated rather than loaded: a
gradient, a pixel-art icon, a procedurally painted landscape, a sprite sheet.
Any straight RGBA bytes the frontend computes become a picture with
`ImageSource::from_rgba_vec` (or `from_rgba` from a slice).

**The shape.** A small float canvas (`Paint`) composites straight colours
source-over with fractional coverage, then converts to RGBA bytes. Pictures are
built once, in a scene's constructor, and reused every frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
/// A straight-alpha RGBA canvas in floats (0..1, sRGB values), composited source-over.
pub struct Paint {
    pub width: usize,
    pub px: Vec<[f32; 4]>,
}

impl Paint {
    pub fn new(width: usize, height: usize) -> Paint {
        Paint { width, px: vec![[0.0; 4]; width * height] }
    }

    /// Puts a straight colour over the pixel at `coverage`.
    pub fn over(&mut self, x: usize, y: usize, c: [f32; 4], coverage: f32) {
        let a = c[3] * coverage;
        if a <= 0.0 {
            return;
        }
        let d = &mut self.px[y * self.width + x];
        let out_a = a + d[3] * (1.0 - a);
        for i in 0..3 {
            d[i] = (c[i] * a + d[i] * d[3] * (1.0 - a)) / out_a;
        }
        d[3] = out_a;
    }

    /// The coverage of an ellipse over a pixel (4 x 4 samples).
    pub fn ellipse_coverage(x: usize, y: usize, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
        let mut inside = 0;
        for sy in 0..4 {
            for sx in 0..4 {
                let px = x as f32 + (sx as f32 + 0.5) / 4.0 - cx;
                let py = y as f32 + (sy as f32 + 0.5) / 4.0 - cy;
                if (px / rx).powi(2) + (py / ry).powi(2) <= 1.0 {
                    inside += 1;
                }
            }
        }
        inside as f32 / 16.0
    }

    pub fn to_rgba(&self) -> Vec<u8> {
        self.px.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect()
    }
}
```

A pixel-art picture straight from a character map:

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
const HEART_MAP: [&str; 11] = ["..XXX...XXX..", ".XoowX.XoooX.", "XoowwoXoooooX", "XoowooooooooX", "XoooooooooooX", ".XoooooooooX.", "..XoooooooX..", "...XoooooX...", "....XoooX....", ".....XoX.....", "......X......"];

// ...
pub fn pixel_heart() -> ImageSource {
    let mut rgba = Vec::new();
    for row in HEART_MAP {
        for ch in row.chars() {
            rgba.extend_from_slice(&match ch {
                'X' => [60, 20, 40, 255],
                'o' => [230, 50, 80, 255],
                'w' => [255, 230, 235, 255],
                _ => [0, 0, 0, 0],
            });
        }
    }
    ImageSource::from_rgba_vec(rgba, 13, 11).unwrap()
}
```

**Watch for.**
- Bytes are straight (not premultiplied) alpha, sRGB-encoded, rows from the
  top; the GPU premultiplies.
- Make the picture once. A new `ImageSource` every frame is a whole upload
  every frame; reuse the source when the pixels do not change.

### Colour a generated picture with a colour ramp

**When you want this.** A generated value (heat, height, noise) should map
onto a palette - a flame from black-red through orange to white.
`ColorRamp::from_colors` spreads colours evenly over 0..1 and `at(t)` reads one
back; `to_rgba32` gives the four bytes for a picture.

**The shape.** A twelve-cell flame sprite sheet: each pixel's "heat" comes from
fractal noise rising with the cell's time, shaped by its position, and is
looked up in the ramp.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
pub fn flame_sheet() -> ImageSource {
    const W: usize = 16;
    const H: usize = 24;
    const FRAMES: usize = 12;
    let ramp = ColorRamp::from_colors(&[Color::from_rgba(80, 0, 0, 0), Color::from_rgb(200, 30, 10), Color::from_rgb(255, 140, 20), Color::from_rgb(255, 230, 120), Color::WHITE]).unwrap();
    let mut rgba = Vec::with_capacity(W * FRAMES * H * 4);
    for y in 0..H {
        for x in 0..W * FRAMES {
            let frame = x / W;
            let (fx, fy) = ((x % W) as f64 + 0.5, y as f64 + 0.5);
            let t = frame as f64 / FRAMES as f64;
            let n = fractal(fx * 0.28, fy * 0.22 + t * 6.0, 7, 3);
            let across = ((fx - W as f64 / 2.0) / (W as f64 / 2.0)).abs();
            let up = 1.0 - fy / H as f64;
            let heat = (1.1 - across * (0.6 + up) - up) + n * 0.5;
            rgba.extend_from_slice(&ramp.at(heat.clamp(0.0, 1.0)).to_rgba32());
        }
    }
    ImageSource::from_rgba_vec(rgba, (W * FRAMES) as u32, H as u32).unwrap()
}
```

**See also.** "Cut a sprite sheet and play it by time"; AGENT-README "GRADIENTS
AND FADES" for the ramp type.

### Fill a picture per pixel on the CPU and let the GPU stretch it

**Also seen in.** noise.rs (an exact CPU noise fill shown as a small picture)

**When you want this.** A look is easiest to write as one formula per pixel - a
sky with a sun, its glow and its reflection in rippling water - and values past
1.0 (a bright sun core) should be tone-mapped rather than clipped. The browser
gives the frontend one thread, so the trick is to compute a SMALL image and let
the renderer stretch it over the panel.

**The shape.** A `DrawingPlaneImage` (four float planes, straight alpha) is made
at half the panel's size each frame; `fill_with(|x, y| [r, g, b, a])` runs the
formula (in the panel's coordinates, scaled back up), `apply_tone_curve` maps
values above 1 down, `ImageSource::from_plane_image` turns it into a picture and
`session.draw_image` draws it into the full-size rectangle with linear sampling
on the active layer.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/procedural.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let t = seconds / self.duration_seconds();
        let sun_x = (260.0 + (960.0 - 260.0) * Easing::sine_in_out(t)) as f32;
        let sun_y = (150.0 + (300.0 - 150.0) * t) as f32;
        let time = seconds as f32;
        let (w, h) = (PANEL_WIDTH as u32 / SCALE, PANEL_HEIGHT as u32 / SCALE);
        let mut panel = DrawingPlaneImage::new(w, h).unwrap();
        let s = SCALE as f32;
        panel.fill_with(|x, y| sky(x as f32 * s, y as f32 * s, sun_x, sun_y, time));
        panel.apply_tone_curve(0.15, 1.08);
        let picture = ImageSource::from_plane_image(&panel).unwrap();
        self.frame.set_time(seconds);
        self.frame.get_layer_mut("Panel").unwrap().clear();
        self.frame.set_active_layer("Panel");
        self.frame.draw_image(&picture, RectangleF::new(PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT), ImageSampling::Linear).unwrap();
```

The formula is a plain function of the point and the time; a pixel below the
horizon samples the sky mirrored and displaced by a ripple, and the sun's core is
brighter than 1:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/procedural.rs
fn sky(x: f32, y: f32, sun_x: f32, sun_y: f32, time: f32) -> [f32; 4] {
    let (mut sample_y, mut shade) = (y, 1.0f32);
    if y >= HORIZON {
        let depth = (y - HORIZON) / (PANEL_HEIGHT - HORIZON);
        let ripple = (x * 0.045 + y * 0.6 - time * 3.1).sin() * (2.0 + 14.0 * depth);
        sample_y = (HORIZON - (y - HORIZON) - ripple).clamp(0.0, HORIZON - 1.0);
        shade = 0.72 - 0.35 * depth;
    }
    let h = sample_y / HORIZON;
    let mut c = [0.10 + 0.85 * h * h, 0.08 + 0.38 * h, 0.32 - 0.12 * h];
    let (dx, dy) = (x - sun_x, sample_y - sun_y);
    let distance = (dx * dx + dy * dy).sqrt();
    if distance < 46.0 {
        c = [2.4, 2.0, 1.3];
    } else {
        let g = (-(distance - 46.0) / 70.0).exp();
        c = [c[0] + 1.0 * g, c[1] + 0.55 * g, c[2] + 0.25 * g];
    }
    [c[0] * shade, c[1] * shade, c[2] * shade, 1.0]
}
```

**Watch for.**
- Plane work is CPU work on the page's only thread: a whole 1280 x 720 image
  costs milliseconds to tens of milliseconds per operation. Keep planes small and
  let the renderer stretch them.
- A new picture every frame is an upload every frame (the page's stats line shows
  `image_uploads` and `image_upload_bytes`).
- Whole-frame looks (bloom, vignette, tone curve) on drawn content belong on the
  GPU instead - see "Put bloom, vignette and tone curve on a layer as GPU
  passes, and animate a blur" in BLUEPRINTS-Animation-FillsPathsAndEffects.md.

**See also.** "Put bloom, vignette and tone curve on a layer as GPU passes, and
animate a blur" in BLUEPRINTS-Animation-FillsPathsAndEffects.md; the
AGENT-README sections PIXEL PLANES and THE GPU VERSIONS.

## Drawing and animating pictures

### Draw pixel art sharp with nearest sampling

**Also seen in.** sprites.rs (the flame drawn nearest beside bilinear)

**When you want this.** A small picture is drawn large and should keep hard
pixel edges. `ImageSampling::Nearest` does it; the default, `Linear`, blends.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/images.rs
        let nearest = ImageShapeOptions { sampling: ImageSampling::Nearest, ..ImageShapeOptions::default() };
        session.draw_shape(ImageShape::new(heart.clone(), RectangleF::new(90.0, 450.0, 221.0, 187.0), nearest).unwrap());
        session.draw_shape(ImageShape::new(heart, RectangleF::new(490.0, 450.0, 221.0, 187.0), ImageShapeOptions::default()).unwrap());
```

### Animate a picture's transform, opacity and tint with tracks

**When you want this.** A picture should turn, scale, pulse and change
colour over time. `session.draw_image` returns the element's id; bind tracks
to its `Anchor`, `Rotation`, `Scale`, `Opacity` and `Tint`.

**The shape.** The anchor (the point rotation and scale are about) is set by
a one-key point track. A float track loops with
`with_loop_mode(TrackLoopMode::Loop)`; a `ColorTrack` from keys drives the
tint, which multiplies the picture's channels.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/images.rs
        session.add_layer("Pictures", INK);
        let turning = session.draw_image(&landscape, RectangleF::new(60.0, 140.0, PICTURE_WIDTH, PICTURE_HEIGHT), ImageSampling::Linear).unwrap();
        let mut a = session.animations_mut();
        a.bind(turning, AnimatedProperty::Anchor, points(&[(0.0, 220.0, 240.0, L)])).unwrap();
        a.bind(turning, AnimatedProperty::Rotation, floats(&[(0.0, -12.0, L), (4.0, 12.0, EasingKind::SineInOut), (8.0, -12.0, EasingKind::SineInOut)])).unwrap();
        a.bind(turning, AnimatedProperty::Scale, floats(&[(0.0, 0.8, L), (4.0, 0.95, EasingKind::SineInOut), (8.0, 0.8, EasingKind::SineInOut)])).unwrap();
        a.bind(turning, AnimatedProperty::Opacity, floats(&[(0.0, 1.0, L), (2.0, 0.35, EasingKind::SineInOut), (4.0, 1.0, EasingKind::SineInOut)]).with_loop_mode(TrackLoopMode::Loop)).unwrap();
```

A second copy takes a tint track:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/images.rs
        let tinted = session.draw_image(&landscape, RectangleF::new(900.0, 140.0, PICTURE_WIDTH, PICTURE_HEIGHT), ImageSampling::Linear).unwrap();
        let tints = ColorTrack::from_keys(&[(0.0, Color::WHITE, L), (2.5, Color::from_rgb(255, 170, 110), EasingKind::SineInOut), (5.0, Color::from_rgb(70, 90, 170), EasingKind::SineInOut), (8.0, Color::WHITE, EasingKind::SineInOut)]).unwrap();
        session.animations_mut().bind(tinted, AnimatedProperty::Tint, tints).unwrap();
```

Between the two, the same scene zooms and pans a third copy through its source
rectangle; that one is in "Rebuild a shape every frame with AnimatedShape".

**See also.** "Bind keyframe tracks to element properties and let set_time do
the rest" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; AGENT-README "THE
ANIMATION MODEL: TRACKS, BINDINGS, TRANSFORMS, GROUPS, TIME WINDOWS, CAMERA,
LAYOUT".

### Rebuild a shape every frame with AnimatedShape

**Also seen in.** sprites.rs (the current-cell outline)

**When you want this.** A shape's geometry depends on the time in a way no
bindable property covers - here a picture's source rectangle that shrinks and
drifts to zoom and pan. `AnimatedShape::new(closure, start)` asks the closure
for the shape at each time; return `None` to draw nothing.

**The shape.** The closure captures what it needs (a cloned `ImageSource`),
computes the source rectangle from the time, and returns a fresh `ImageShape`
converted to `DrawingShape`. A `ping_pong` helper gives an eased 0-to-1-and-back
value.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/images.rs
        // Zoom and pan: the source rectangle shrinks towards the sun and drifts.
        let zoomed = landscape.clone();
        session.draw_shape(AnimatedShape::new(
            move |t| {
                let u = ping_pong(t, 8.0);
                let w = (PICTURE_WIDTH as f64 - 220.0 * u).round() as i32;
                let h = (w as f64 * PICTURE_HEIGHT as f64 / PICTURE_WIDTH as f64).round() as i32;
                let x = ((PICTURE_WIDTH as f64 - w as f64) * (0.15 + 0.6 * u)).round() as i32;
                let y = ((PICTURE_HEIGHT as f64 - h as f64) * 0.3).round() as i32;
                ImageShape::new(zoomed.clone(), RectangleF::new(480.0, 140.0, PICTURE_WIDTH, PICTURE_HEIGHT), ImageShapeOptions { source_rectangle: Some(Rectangle::new(x, y, w, h)), ..ImageShapeOptions::default() }).ok().map(DrawingShape::from)
            },
            0.0,
        ));
```

The eased back-and-forth helper:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
pub fn ping_pong(seconds: f64, period: f64) -> f64 {
    let phase = (seconds % period) / period;
    Easing::sine_in_out(if phase < 0.5 { 2.0 * phase } else { 2.0 - 2.0 * phase })
}
```

**Watch for.** The closure runs for every frame drawn, so keep it to building
the shape; heavy work (decoding, generating pixels) belongs in the constructor.

## Sprite sheets

### Cut a sprite sheet and play it by time

**When you want this.** A flip-book animation: a strip of frames in one
picture, played at a frame rate as a loop, a ping-pong, or once and held. The
frame shown is a function of the session time, so seeking and pausing work
with no extra state.

**The shape.** `SpriteSheet::from_grid(&image, columns, rows, frame_count)`
cuts the picture into cells (copying each, so cells never bleed into each
other). `session.draw_sprite(&sheet, destination, SpriteShapeOptions {...})`
adds a sprite to the active layer; `SpriteShape::new` makes one you can adjust
first - a playback start time, a tint, a fixed frame index - before
`draw_shape`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/sprites.rs
    pub fn new(fonts: &FontRegistry) -> SpriteScene {
        let ball_image = ball_sheet();
        let balls = SpriteSheet::from_grid(&ball_image, 8, 1, 0).unwrap();
        let flames = SpriteSheet::from_grid(&flame_sheet(), 12, 1, 0).unwrap();
        let mut session = create_frame_session(fonts, TITLE, DESCRIPTION);
        let notes = session.add_layer("Notes", DIM);
        label(notes, fonts, "the generated sheet (8 cells), the loop's current cell outlined", 40.0, 130.0, 14.0, DIM, TextAlign::Left);
        label(notes, fonts, "Loop, 12 fps", 130.0, 548.0, 14.0, DIM, TextAlign::Center);
        label(notes, fonts, "PingPong, 12 fps", 345.0, 548.0, 14.0, DIM, TextAlign::Center);
        label(notes, fonts, "Hold (starts at 2 s)", 560.0, 548.0, 14.0, DIM, TextAlign::Center);
        label(notes, fonts, "FrameIndex from a track", 775.0, 548.0, 14.0, DIM, TextAlign::Center);
        label(notes, fonts, "flame from noise:", 1086.0, 548.0, 14.0, DIM, TextAlign::Center);
        label(notes, fonts, "nearest | bilinear | tinted", 1086.0, 568.0, 14.0, DIM, TextAlign::Center);
        label(notes, fonts, "SpriteSheet::from_grid cuts each cell into its own picture, so cells never bleed into each other", 40.0, 660.0, 14.0, DIM, TextAlign::Left);
        session.add_layer("Sprites", INK);
        let floor = Color::from_rgb(30, 33, 46);
        session.draw_shape(fill_rect(40.0, 146.0, CELL * 8.0, CELL, Some(floor), 0.0));
        session.draw_image(&ball_image, RectangleF::new(40.0, 146.0, CELL * 8.0, CELL), ImageSampling::Linear).unwrap();
        for i in 0..4 {
            session.draw_shape(fill_rect(30.0 + i as f32 * 215.0, 320.0, 200.0, 200.0, Some(floor), 12.0));
        }
        let timed = |fps: f64, playback: SpritePlayback| SpriteShapeOptions { frames_per_second: fps, playback, sampling: ImageSampling::Linear };
        session.draw_sprite(&balls, RectangleF::new(30.0, 320.0, 200.0, 200.0), timed(12.0, SpritePlayback::Loop)).unwrap();
        session.draw_sprite(&balls, RectangleF::new(245.0, 320.0, 200.0, 200.0), timed(12.0, SpritePlayback::PingPong)).unwrap();
        let mut hold = SpriteShape::new(balls.clone(), RectangleF::new(460.0, 320.0, 200.0, 200.0), timed(6.0, SpritePlayback::Hold)).unwrap();
        hold.set_playback_start_time(2.0).unwrap();
        session.draw_shape(hold);
        let stepped = session.draw_sprite(&balls, RectangleF::new(675.0, 320.0, 200.0, 200.0), SpriteShapeOptions::default()).unwrap();
        session.animations_mut().bind(stepped, AnimatedProperty::FrameIndex, floats(&[(0.0, 0.0, L), (4.0, 7.99, EasingKind::SineInOut), (8.0, 0.0, EasingKind::SineInOut)])).unwrap();
        let flame = |x: f32, sampling: ImageSampling| SpriteShape::new(flames.clone(), RectangleF::new(x, 340.0, 16.0 * 7.0, 24.0 * 7.0), SpriteShapeOptions { frames_per_second: 10.0, playback: SpritePlayback::Loop, sampling }).unwrap();
        session.draw_shape(flame(915.0, ImageSampling::Nearest));
        session.draw_shape(flame(1030.0, ImageSampling::Linear));
        session.draw_shape(flame(1145.0, ImageSampling::Nearest).with_tint(Some(Color::from_rgb(255, 120, 210))).with_frame_index(5));
```

**Watch for.**
- `SpritePlayback::Hold` waits until the playback start time, plays once and
  stays on the last frame.
- `with_frame_index(5)` offsets which cell the timing starts from; binding
  `AnimatedProperty::FrameIndex` to a float track steps the sprite by hand
  (the value is rounded down, so end a track at 7.99 to reach the eighth cell
  without wrapping).

**See also.** AGENT-README "PICTURES AND SPRITES".

### Mark a sprite's current frame with an animated shape

**When you want this.** Something else on the frame must follow a sprite's
current cell - a highlight on the sheet, a counter, a sound cue.
`SpriteShape::get_frame_at(t)` answers which cell a sprite shows at any time,
with the same arithmetic the renderer uses.

**The shape.** A second `SpriteShape` with the same options is kept only to
ask it the frame; an `AnimatedShape` closure builds an outline rectangle over
that cell for every time the session renders.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/sprites.rs
        // The loop's current cell, outlined on the sheet: the same frame arithmetic as the sprite.
        let looping = SpriteShape::new(balls, RectangleF::new(30.0, 320.0, 200.0, 200.0), timed(12.0, SpritePlayback::Loop)).unwrap();
        session.add_layer("Now", ACCENT);
        session.draw_shape(AnimatedShape::new(move |t| Some(outline_rect(40.0 + looping.get_frame_at(t) as f32 * CELL, 146.0, CELL, CELL, 3.0, Some(ACCENT), 0.0).into()), 0.0));
```

**See also.** "Rebuild a shape every frame with AnimatedShape".

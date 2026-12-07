# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: cameras, masks and safe areas

These recipes cover what decides where, and how much, of a drawing is seen:
a session camera that pans, zooms and rolls through bound tracks while
layers follow it by their parallax and a header or a HUD stays fixed to the
frame; groups clipped to a still panel; masks inside and outside a path on a
group or a layer, and a layer shown through another layer's matte; masks that
move every frame, as a spotlight and as a dissolve through thresholded noise;
and safe areas - preset guides for social and broadcast formats previewed
over the frame with a list of the elements that stray into the unsafe zones,
and one scene description laid out against anchors of the safe rectangle for
frames of several shapes.

Reach for this file when a scene is larger than the frame, when content must
show only through a shape, or when the same animation has to be produced for
a portrait post and a landscape video without two sets of coordinates.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Move a camera over layers with parallax, keeping a HUD fixed to the frame](#move-a-camera-over-layers-with-parallax-keeping-a-hud-fixed-to-the-frame)
- [Zoom and roll a camera while header layers stay still](#zoom-and-roll-a-camera-while-header-layers-stay-still)
- [Clip a turning group to a still panel and fade an element in with a time window](#clip-a-turning-group-to-a-still-panel-and-fade-an-element-in-with-a-time-window)
- [Mask a group, a layer, and a layer through another layer's matte](#mask-a-group-a-layer-and-a-layer-through-another-layers-matte)
- [Move a mask every frame: a spotlight and a dissolve](#move-a-mask-every-frame-a-spotlight-and-a-dissolve)
- [Preview safe-area guides over a frame and list what reaches into the unsafe zones](#preview-safe-area-guides-over-a-frame-and-list-what-reaches-into-the-unsafe-zones)
- [Lay out one scene description for several frame shapes against a safe area](#lay-out-one-scene-description-for-several-frame-shapes-against-a-safe-area)

## Related blueprints

- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the tracks and binding targets the camera uses, and second sessions drawn into a box of the frame
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - the paths masks are cut from, and effects that scale with the camera's zoom
- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - captions placed inside a safe-area guide
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - generated pictures, such as the dissolve's noise matte
- [BLUEPRINTS-Animation-FormationsAndCombinedMotion.md](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md) - a matte layer that stays hidden, and transform anchors
- [BLUEPRINTS-Animation-WipesBlendsAndLooks.md](BLUEPRINTS-Animation-WipesBlendsAndLooks.md) - wipes and blends between whole sessions
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Cameras and parallax

### Move a camera over layers with parallax, keeping a HUD fixed to the frame

**When you want this.** A landscape should pan, zoom and roll like a camera move,
with far layers moving less than near ones for depth, while the title and a HUD
stay put on the screen.

**The shape.** `session.set_camera(Some(DrawingCamera::new()))` gives the
session a camera; tracks bind to it with `BindingTarget::Camera` (`Position`
pans, `Scale` zooms, `Rotation` rolls). Each layer follows the camera by its
parallax (`layer.set_parallax(p)`): 1 moves with the scene, 0 is fixed to the
frame, in between moves less. After `set_time`, `session.camera()` reads the
camera's current pan, zoom and roll.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/camera.rs
fn add_hills(session: &mut DrawingSession, name: &str, parallax: f32, baseline: f32, height: f32, frequency: f64, color: Color) {
    let layer = session.add_layer(name, color);
    layer.set_parallax(parallax).unwrap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/camera.rs
        add_hills(&mut session, "Far hills", 0.4, 470.0, 70.0, 0.006, Color::from_rgb(40, 44, 92));
        add_hills(&mut session, "Near hills", 0.75, 540.0, 60.0, 0.011, Color::from_rgb(56, 72, 120));
```

The header and the HUD at parallax 0, then the camera and its tracks:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/camera.rs
        add_header(&mut session, TITLE, DESCRIPTION, true);
        session.get_layer_mut("Header").unwrap().set_parallax(0.0).unwrap();
        let hud = session.add_layer("Hud", ACCENT);
        hud.set_parallax(0.0).unwrap();
        hud.add_shape(fill_rect(0.0, 664.0, FRAME_WIDTH as f32, 56.0, Some(Color::from_rgba(12, 14, 34, 200)), 0.0));
        hud.add_shape(line(630.0, 360.0, 650.0, 360.0, 1.5, Some(Color::from_rgba(255, 176, 72, 160))));
        hud.add_shape(line(640.0, 350.0, 640.0, 370.0, 1.5, Some(Color::from_rgba(255, 176, 72, 160))));
        session.add_layer("Readout", INK).set_parallax(0.0).unwrap();
        session.set_camera(Some(DrawingCamera::new()));
        let mut a = session.animations_mut();
        a.bind(BindingTarget::Camera, AnimatedProperty::Position, points(&[(0.0, -300.0, 0.0, L), (4.5, 500.0, 0.0, EasingKind::SineInOut), (8.0, -100.0, 0.0, EasingKind::SineInOut)])).unwrap();
        a.bind(BindingTarget::Camera, AnimatedProperty::Scale, floats(&[(0.0, 1.0, L), (3.0, 1.0, L), (5.0, 1.7, EasingKind::CubicInOut), (7.5, 1.0, EasingKind::CubicInOut)])).unwrap();
        a.bind(BindingTarget::Camera, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (4.0, 6.0, EasingKind::SineInOut), (8.0, -2.0, EasingKind::SineInOut)])).unwrap();
```

Reading the camera back for a read-out:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/camera.rs
        self.session.set_time(seconds);
        let camera = *self.session.camera().unwrap();
        let text = format!("camera pan {:.0} px, zoom {:.2}x, roll {:.1} deg   parallax: stars 0.15, far 0.4, near 0.75, ground 1, HUD 0", camera.pan().x, camera.zoom(), camera.rotation());
```

**Watch for.**
- With parallax between 0 and 1, pan and roll are multiplied by the parallax and
  zoom is raised to its power.
- Draw layers that move with the scene wider than the frame (the hills run from
  -1400 to 2700 here), or the pan shows their edges.
- `set_parallax` returns a `Result`; the scene unwraps it.
- Every layer the camera must not move needs parallax 0, the header layer
  included.

**See also.** "Bind keyframe tracks to element properties and let set_time do
the rest" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Zoom and roll a
camera while header layers stay still"; the AGENT-README section THE ANIMATION
MODEL (DrawingCamera).

### Zoom and roll a camera while header layers stay still

**Also seen in.** camera.rs (a camera that pans as well, over parallax layers)

**When you want this.** The world moves under a camera - zoom, pan, roll -
but titles, captions and read-outs must stay where they are on screen. A
session camera with bound tracks moves every layer; a layer with parallax 0
ignores it.

**The shape.** `session.set_camera(Some(DrawingCamera::new()))`, then bind
`BindingTarget::Camera` to `Scale` (zoom) and `Rotation` (roll). Layers that
must stay still get `set_parallax(0.0)`. The scene keeps its own copies of the
zoom and roll tracks so it can print their values with `evaluate(seconds)` on
a read-out layer it clears and refills each frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/effects_follow.rs
        add_header(&mut session, TITLE, DESCRIPTION, true);
        session.get_layer_mut("Header").unwrap().set_parallax(0.0).unwrap();
        let hud = session.add_layer("Hud", INK);
        hud.set_parallax(0.0).unwrap();
        hud.add_shape(fill_rect(0.0, 652.0, FRAME_WIDTH as f32, 68.0, Some(BACKDROP), 0.0));
        label(hud, fonts, "ShadowDirection::FixedInScene - the light stays put", 340.0, 676.0, 15.0, INK, TextAlign::Center);
        label(hud, fonts, "the star: glow and shadow scale with the element", 640.0, 700.0, 13.0, DIM, TextAlign::Center);
        label(hud, fonts, "ShadowDirection::RotatesWithElement - turns with it", 940.0, 676.0, 15.0, INK, TextAlign::Center);
        session.add_layer("Readout", ACCENT).set_parallax(0.0).unwrap();
        let zoom = floats(&[(0.0, 0.85, L), (2.5, 1.45, EasingKind::SineInOut), (5.5, 0.85, EasingKind::SineInOut), (8.0, 0.85, L)]);
        let roll = floats(&[(0.0, 0.0, L), (4.0, 0.0, L), (5.5, 14.0, EasingKind::SineInOut), (7.5, 0.0, EasingKind::SineInOut)]);
        session.set_camera(Some(DrawingCamera::new()));
        let mut a = session.animations_mut();
        a.bind(BindingTarget::Camera, AnimatedProperty::Scale, zoom.clone()).unwrap();
        a.bind(BindingTarget::Camera, AnimatedProperty::Rotation, roll.clone()).unwrap();
        EffectsFollowScene { session, fonts: fonts.clone(), zoom, roll }
```

The per-frame read-out:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/effects_follow.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        let text = format!("camera zoom {:.2}x  roll {:.0} deg", self.zoom.evaluate(seconds).unwrap_or(1.0), self.roll.evaluate(seconds).unwrap_or(0.0));
        let fonts = self.fonts.clone();
        let readout = self.session.get_layer_mut("Readout").unwrap();
        readout.clear();
        label(readout, &fonts, &text, 1248.0, 46.0, 16.0, ACCENT, TextAlign::Right);
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.** Shadows, glows and blurs scale with the camera zoom, in
proportion to the objects - this scene exists to show it.

**See also.** "Move a camera over layers with parallax, keeping a HUD fixed to
the frame"; "Keep a shadow's direction fixed while the element turns" in
BLUEPRINTS-Animation-FillsPathsAndEffects.md.

## Clips and masks

### Clip a turning group to a still panel and fade an element in with a time window

**When you want this.** Content moves inside a fixed panel and must never
leave it, and one element should appear only after a moment.

**The shape.** The moving content is a `DrawingGroup` with its own transform
(`DrawingTransform::rotate`), placed inside a second, still group whose mask is
`DrawingMask::inside(PathGeometry::rectangle(...))` - a mask is in the
coordinates of what it masks, so the still group's mask stays put while the
inner group turns. `with_time_window(Some(2.0), None)` keeps an element hidden
before 2 seconds. The inner group's id is taken before it is moved into the
panel so its rotation can still be bound.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/images.rs
        // Emblems over transparency in a turning group, kept to the panel by a still group's mask.
        let mut emblems = DrawingGroup::new(None);
        emblems.add(ImageShape::new(emblem.clone(), RectangleF::new(PANEL.x + 60.0, PANEL.y + 75.0, 100.0, 100.0), ImageShapeOptions::default()).unwrap());
        let late = ImageShape::new(emblem, RectangleF::new(PANEL.x + 200.0, PANEL.y + 75.0, 100.0, 100.0), ImageShapeOptions { tint: Some(Color::from_rgba(150, 220, 255, 200)), ..ImageShapeOptions::default() }).unwrap();
        emblems.add(DrawingShape::from(late).with_time_window(Some(2.0), None));
        let centre = PointF::new(PANEL.x + PANEL.width / 2.0, PANEL.y + PANEL.height / 2.0);
        let emblems = DrawingShape::from(emblems).with_transform(DrawingTransform::rotate(0.0, centre));
        let emblem_id = emblems.id();
        let mut panel = DrawingGroup::new(None);
        panel.add(emblems);
        panel.set_mask(Some(DrawingMask::inside(PathGeometry::rectangle(PANEL))));
        session.draw_shape(panel);
        session.animations_mut().bind(emblem_id, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (8.0, 360.0, L)])).unwrap();
```

**See also.** "Mask a group, a layer, and a layer through another layer's
matte".

### Mask a group, a layer, and a layer through another layer's matte

**When you want this.** Content should show only inside a shape (a star),
only outside one (a keyhole cut through a card), or only where another
layer draws (stripes visible through big letters).

**The shape.** `DrawingMask::inside(path)` and `DrawingMask::outside(path)`
go on a group (`group.set_mask`) or a layer (`layer.set_mask`); a group's
mask turns with the group. `DrawingMask::from_layer(name, invert)` uses a
named layer of the same session as a matte; hide that layer with
`set_is_visible(false)` so it is used only as the matte. A path with holes is
built with `PathGeometryBuilder`. A layer also takes effects - here a drop
shadow round the card's cut-out shape.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/clip_mask.rs
        // Inside a star: a group of stripes and dots, masked by a star in the group's coordinates.
        session.add_layer("Star", INK);
        let mut striped = DrawingGroup::new(None);
        for i in 0..14u8 {
            striped.add(fill_rect(60.0 + i as f32 * 26.0, 90.0, 27.0, 340.0, Some(Color::from_rgb(120 + i * 9, 60 + i * 12, 220 - i * 10)), 0.0));
        }
        for i in 0..5 {
            striped.add(disc(150.0 + i as f32 * 40.0, 180.0 + i as f32 * 40.0, 18.0, Some(Color::from_rgba(255, 255, 255, 170))));
        }
        striped.set_mask(Some(DrawingMask::inside(PathGeometry::star(PointF::new(230.0, 260.0), 135.0, 58.0, 5, 0.0).unwrap())));
        let striped = session.draw_shape(striped);
        let mut a = session.animations_mut();
        a.bind(striped, AnimatedProperty::Anchor, points(&[(0.0, 230.0, 260.0, L)])).unwrap();
        a.bind(striped, AnimatedProperty::Rotation, floats(&[(0.0, 0.0, L), (8.0, 144.0, L)])).unwrap();

        // Outside a keyhole: dots drift behind a card with a hole cut through it.
        session.add_layer("Behind", ACCENT);
        let mut dots = DrawingGroup::new(None);
        for row in 0..8u8 {
            for column in 0..20u8 {
                dots.add(disc(420.0 + column as f32 * 36.0 + (row % 2) as f32 * 18.0, 70.0 + row as f32 * 48.0, 10.0, Some(Color::from_rgb(200 + row * 6, 100 + column * 7, 80))));
            }
        }
        let dots = session.draw_shape(dots);
        session.animations_mut().bind(dots, AnimatedProperty::Position, points(&[(0.0, 0.0, 0.0, L), (8.0, -180.0, 40.0, L)])).unwrap();
        session.get_layer_mut("Behind").unwrap().set_mask(Some(DrawingMask::inside(PathGeometry::rounded_rectangle(RectangleF::new(470.0, 120.0, 340.0, 270.0), 16.0))));
        let card = session.add_layer("Card", Color::from_rgb(60, 66, 90));
        card.add_shape(fill_rect(470.0, 120.0, 340.0, 270.0, None, 16.0));
        card.add_shape(codebrix_webgpu_animation::shapes::TextShape::new("THROUGH THE KEYHOLE", 640.0, 368.0, 16.0, fonts, TextShapeOptions { color: Some(Color::from_rgb(200, 205, 225)), align: TextAlign::Center, tracking: 0.12, ..TextShapeOptions::default() }).unwrap());
        let keyhole = PathGeometryBuilder::new().add_circle(PointF::new(640.0, 210.0), 48.0).add_polygon(&[PointF::new(615.0, 230.0), PointF::new(665.0, 230.0), PointF::new(690.0, 330.0), PointF::new(590.0, 330.0)], true).build();
        card.set_mask(Some(DrawingMask::outside(keyhole)));
        card.set_effects(Some(DrawingEffects::drop_shadow(PointF::new(0.0, 0.0), 10.0, Color::from_rgba(0, 0, 0, 200)).unwrap()));
```

The matte: a hidden layer holds the text, and the stripes' layer shows only
where it covers.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/clip_mask.rs
        // A layer matte: moving stripes shown only where the hidden matte layer's text is.
        let matte = session.add_layer("Matte", Color::WHITE);
        matte.set_is_visible(false);
        matte.add_shape(codebrix_webgpu_animation::shapes::TextShape::new("MATTE", 340.0, 625.0, 165.0, fonts, TextShapeOptions { align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap());
        session.add_layer("Stripes", INK);
        session.draw_shape(RectangleShape::with_fill(40.0, 440.0, 600.0, 230.0, LinearGradientFill::from_colors(PointF::new(40.0, 0.0), PointF::new(640.0, 0.0), Color::from_rgb(255, 120, 80), Color::from_rgb(120, 120, 255)).unwrap().into(), 0.0).unwrap());
        let mut moving = DrawingGroup::new(Some(Color::from_rgba(255, 255, 255, 110)));
        for i in 0..30 {
            moving.add(LineShape::new(-200.0 + i as f32 * 40.0, 680.0, -60.0 + i as f32 * 40.0, 430.0, LineShapeOptions { stroke_thickness: 12.0, color: None }).unwrap());
        }
        let moving = session.draw_shape(moving);
        session.animations_mut().bind(moving, AnimatedProperty::Position, points(&[(0.0, 0.0, 0.0, L), (8.0, 160.0, 0.0, L)])).unwrap();
        session.get_layer_mut("Stripes").unwrap().set_mask(Some(DrawingMask::from_layer("Matte", false)));
```

**Watch for.**
- A matte names a layer OF THE SAME SESSION. A name the session does not have
  covers nothing and is reported once: read `session.take_reports()` after
  drawing and log them.
- The content is drawn whole first and the mask multiplies its coverage once,
  so overlapping elements show no seam.

**See also.** AGENT-README "MASKS AND EFFECTS".

### Move a mask every frame: a spotlight and a dissolve

**When you want this.** A mask itself is animated - a circle of light that
wanders over text, or a noise threshold that eats a panel away. Replace the
layer's mask (or the matte layer's content) inside `render`, before the session
renders.

**The shape.** Two copies of the same text sit on two layers, dim and bright;
the bright layer's mask is a new `DrawingMask::inside(PathGeometry::circle(...))`
at the light's position each frame. For the dissolve, a hidden "Dissolve
matte" layer is cleared and refilled each frame with a picture whose alpha is
thresholded noise; the dissolving layer's mask is `from_layer` on it.

**Code.**

The thresholded-noise picture (noise normalised once to 0..1, then a fresh
alpha mask per threshold):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
pub struct DissolveNoise {
    width: usize,
    height: usize,
    values: Vec<f64>,
}

impl DissolveNoise {
    pub fn new(width: usize, height: usize) -> DissolveNoise {
        let mut values: Vec<f64> = (0..width * height).map(|i| fractal((i % width) as f64 * 0.08, (i / width) as f64 * 0.08, 21, 4)).collect();
        let (low, high) = values.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        for v in &mut values {
            *v = (*v - low) / (high - low);
        }
        DissolveNoise { width, height, values }
    }

    /// The mask for a threshold: (value - threshold) x 10, clamped.
    pub fn mask(&self, threshold: f64) -> ImageSource {
        let rgba: Vec<u8> = self.values.iter().flat_map(|v| [255, 255, 255, (((v - threshold) * 10.0).clamp(0.0, 1.0) * 255.0).round() as u8]).collect();
        ImageSource::from_rgba_vec(rgba, self.width as u32, self.height as u32).unwrap()
    }
}
```

The per-frame work in the scene's `render`:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/clip_mask.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        self.session.set_time(seconds);
        let angle = seconds * std::f64::consts::PI * 2.0 / 4.0;
        let light = PointF::new(1050.0 + (120.0 * angle.cos()) as f32, 260.0 + (70.0 * (angle * 2.0).sin()) as f32);
        self.session.get_layer_mut("Spotlight").unwrap().set_mask(Some(DrawingMask::inside(PathGeometry::circle(light, 85.0))));
        let sweep = ping_pong(seconds, 8.0);
        let threshold = sweep * sweep * 1.25 - 0.15;
        let matte = self.session.get_layer_mut("Dissolve matte").unwrap();
        matte.clear();
        matte.add_shape(ImageShape::new(self.noise.mask(threshold), DISSOLVE_AREA, ImageShapeOptions { sampling: ImageSampling::Linear, ..ImageShapeOptions::default() }).unwrap());
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.** Each `mask(threshold)` call is a new picture and so a new
upload; keep the matte small (this one is 145 x 60, stretched over the area
with linear sampling).

## Safe areas and one layout for several frame shapes

### Preview safe-area guides over a frame and list what reaches into the unsafe zones

**Also seen in.** layout.rs (an overlay per session from the guide it lays out
against)

**When you want this.** The animation will be rendered to video for a platform
whose interface covers parts of the frame (a Reels or TikTok ad, a broadcast
title-safe area, an end screen). You want the unsafe zones drawn over the
preview, and a list of the marked elements - text, mostly - that stray into them.

**The shape.** The portrait and landscape artboards are sessions of their own
with their real calibration sizes. Layers whose elements must stay safe are
marked with `set_is_safe_area_checked(true)`. Each frame the session gets a
`SafeAreaOverlay` for the current guide, and `check_safe_area` returns
`SafeAreaFinding`s naming the element, the zone and, for a combined guide, the
part guide. A guide with a time rule (the end screen) applies only near the end
of a video of a given duration.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/safe_areas.rs
        let mut portrait = create_session(1080, 1920, Color::from_rgb(36, 28, 58), fonts);
        portrait.add_layer("Art", Color::from_rgb(120, 90, 200));
        portrait.draw_circle(540.0, 900.0, 330.0, Some(40.0), Some(Color::from_rgb(150, 110, 230)), false).unwrap();
        portrait.draw_circle(540.0, 900.0, 160.0, None, Some(Color::from_rgb(255, 190, 110)), true).unwrap();
        portrait.add_layer("Words", INK).set_is_safe_area_checked(true);
        portrait.draw_text("Venus Rosette", 540.0, 330.0, 96.0, text(INK, TextAlign::Center)).unwrap();
        portrait.draw_text("Eight years, thirteen Venus years", 540.0, 1420.0, 52.0, text(Color::from_rgb(200, 190, 230), TextAlign::Center)).unwrap();
        portrait.draw_text("Follow for more!", 80.0, 1780.0, 60.0, text(Color::from_rgb(255, 220, 120), TextAlign::Left)).unwrap();
        portrait.draw_circle(990.0, 1350.0, 44.0, None, Some(Color::from_rgb(255, 90, 120)), true).unwrap();
```

The presets, and a guide that combines several:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/safe_areas.rs
        let portrait_guides = vec![
            SafeAreaGuides::instagram_reels_ad(),
            SafeAreaGuides::facebook_stories_ad(),
            SafeAreaGuides::youtube_shorts_ad(),
            SafeAreaGuides::tiktok(),
            SafeAreaGuides::ordinary_portrait_post(),
            SafeAreaGuides::instagram_profile_grid(),
            SafeAreaGuides::instagram_feed_preview(),
            SafeAreaGuide::combine("All portrait ad zones", &[SafeAreaGuides::instagram_reels_ad(), SafeAreaGuides::youtube_shorts_ad(), SafeAreaGuides::tiktok()]).unwrap(),
        ];
        let landscape_guides = vec![SafeAreaGuides::broadcast_title_safe(), SafeAreaGuides::broadcast_action_safe(), SafeAreaGuides::youtube_end_screen()];
```

Each frame: the overlays (one with the video's duration, so its time rule can
apply; one with a varying opacity), then the checks:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/safe_areas.rs
        // The end-screen guide plays against a pretend 30-second video: its clock runs 10 s to 30 s.
        let video_seconds = 10.0 + 20.0 * ((seconds - index as f64 * span) / span);
        self.landscape.set_time(video_seconds);
        self.portrait.set_time(seconds);
        let mut wide_overlay = SafeAreaOverlay::new(landscape_guide.clone());
        wide_overlay.duration = Some(30.0);
        self.landscape.set_safe_area_overlay(Some(wide_overlay));
        let tint = ping_pong(seconds, 5.0) as f32;
        let mut phone_overlay = SafeAreaOverlay::new(portrait_guide.clone());
        phone_overlay.set_opacity(tint).unwrap();
        self.portrait.set_safe_area_overlay(Some(phone_overlay));
        self.frame.get_layer_mut("Notes").unwrap().clear();
        let portrait_findings = self.portrait.check_safe_area(&portrait_guide, Some((1080, 1920)), SafeAreaCheckOptions::default());
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/safe_areas.rs
        let wide_findings = self.landscape.check_safe_area(&landscape_guide, Some((1920, 1080)), SafeAreaCheckOptions { duration: Some(30.0), ..SafeAreaCheckOptions::default() });
```

A finding names the element by id; `find_element` turns it back into the shape
to describe it, and the guide's `time_rule` says whether it applies now:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/safe_areas.rs
        for (i, f) in findings.iter().take(3).enumerate() {
            let name = match session.find_element(f.element()).map(|e| e.kind()) {
                Some(ShapeKind::Text(t)) => t.text().to_string(),
                Some(ShapeKind::Circle(_)) => "CircleShape".to_string(),
                Some(ShapeKind::Rectangle(_)) => "RectangleShape".to_string(),
                _ => "DrawingShape".to_string(),
            };
            let guide_part = match f.guide_name() {
                Some(g) if g != guide.name() => format!("{g}:"),
                _ => String::new(),
            };
            label(notes, &fonts, &format!("\"{}\" in {} {}", truncate(&name), guide_part, f.zone_name().unwrap_or("")), x + 10.0, y + 46.0 + i as f32 * 20.0, 13.0, ACCENT, TextAlign::Left);
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/safe_areas.rs
        if let Some(rule) = landscape_guide.time_rule() {
            let which = if rule.applies_at(Some(video_seconds), Some(30.0)) { "end screen" } else { "before it" };
            label(notes, &fonts, &format!("video at {video_seconds:.1} s of 30 ({which})"), x, WIDE.1 + 20.0, 13.0, ACCENT, TextAlign::Left);
        }
```

**Watch for.**
- The overlay is drawn after the layers, in the pixels of the frame as shown,
  and is not faded with the session; its opacity scales the tint only - the edge
  line stays.
- The overlay is a preview aid: it is drawn live, there is no export.
- The scene borrows each artboard out with `std::mem::take` while it describes
  it, because the describing method needs `&mut self` for the notes layer.

**See also.** "Lay out one scene description for several frame shapes against a
safe area"; the AGENT-README section SAFE AREAS.

### Lay out one scene description for several frame shapes against a safe area

**Also seen in.** safe_areas.rs

**When you want this.** The same animation has to be produced as a 9:16 post and
a 16:9 video. Rather than two sets of coordinates, one function places every
element against anchors of the safe rectangle, with fractions and offsets, and
sizes everything from the frame's short side.

**The shape.** `DrawingLayout::from_guide(calibration_size, Some(&guide),
options)` describes the frame and the guide's safe rectangle. `place_at(anchor,
reference, dx, dy)` gives a point; `place(&LayoutPosition)` gives a point from a
position with fractions and offsets; `place_box((w, h), &LayoutPosition)` gives a
rectangle; `short_side()` and `safe_area()` give sizes. The layout is moved into
an `AnimatedShape` closure to tour the anchors over time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layout.rs
fn position(anchor: LayoutAnchor, options: LayoutPositionOptions) -> LayoutPosition {
    LayoutPosition::new(anchor, LayoutPositionOptions { reference: LayoutReference::SafeArea, ..options }).unwrap()
}

/// The one scene description, for any frame shape.
fn build(calibration_size: (u32, u32), guide: SafeAreaGuide, fonts: &FontRegistry) -> DrawingSession {
    let layout = DrawingLayout::from_guide(calibration_size, Some(&guide), DrawingLayoutGuideOptions::default()).unwrap();
    let (w, h) = layout.calibration_size();
    let mut session = create_session(w, h, Color::from_rgb(34, 30, 56), fonts);
    let unit = layout.short_side();
    session.add_layer("Art", Color::from_rgb(120, 90, 200));
    let centre = layout.place_at(LayoutAnchor::CENTER, LayoutReference::SafeArea, 0.0, 0.0);
    let ring = 0.25 * layout.safe_area().width.min(layout.safe_area().height);
    session.draw_circle(centre.x, centre.y, ring, Some(unit * 0.03), Some(Color::from_rgb(150, 110, 230)), false).unwrap();
    session.draw_circle(centre.x, centre.y, ring * 0.4, None, Some(Color::from_rgb(255, 190, 110)), true).unwrap();
    // The guide's overlay: its unsafe zones tinted, a thin line along the safe edge.
    session.set_safe_area_overlay(Some(SafeAreaOverlay::new(guide)));
    session.add_layer("Words", INK);
    let title = layout.place(&position(LayoutAnchor::TOP_CENTER, LayoutPositionOptions { fraction_y: 0.08, ..LayoutPositionOptions::default() }));
    session.draw_text("Layout anchors", title.x, title.y, unit * 0.06, TextShapeOptions { color: Some(INK), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap();
    let caption = layout.place(&position(LayoutAnchor::BOTTOM_CENTER, LayoutPositionOptions { fraction_y: -0.05, ..LayoutPositionOptions::default() }));
    session.draw_text("centred, 5% above the safe bottom", caption.x, caption.y, unit * 0.045, TextShapeOptions { color: Some(Color::from_rgb(200, 190, 230)), align: TextAlign::Center, ..TextShapeOptions::default() }).unwrap();
    let logo = layout.place_box((unit * 0.1, unit * 0.1), &position(LayoutAnchor::TOP_LEFT, LayoutPositionOptions { offset_x: unit * 0.02, offset_y: unit * 0.02, ..LayoutPositionOptions::default() }));
    session.draw_rectangle(logo.x, logo.y, logo.width, logo.height, None, Some(Color::from_rgb(90, 200, 255)), true, unit * 0.015).unwrap();
    let badge = layout.place_box((unit * 0.16, unit * 0.06), &position(LayoutAnchor::TOP_RIGHT, LayoutPositionOptions { offset_x: -unit * 0.02, offset_y: unit * 0.02, ..LayoutPositionOptions::default() }));
    session.draw_rectangle(badge.x, badge.y, badge.width, badge.height, None, Some(Color::from_rgb(255, 90, 120)), true, unit * 0.03).unwrap();
    // A marker touring the nine anchors of the safe area, one second each.
    session.draw_shape(AnimatedShape::new(
        move |t| {
            let stop = (t.floor() as usize) % TOUR.len();
            let at = layout.place_at(TOUR[stop], LayoutReference::SafeArea, 0.0, 0.0);
            Some(disc(at.x, at.y, unit * 0.035, Some(Color::from_rgb(255, 220, 120))).into())
        },
        0.0,
    ));
    session
}
```

The same function builds both formats; each is drawn into its own box of the
frame:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layout.rs
        let portrait = build((1080, 1920), SafeAreaGuides::instagram_reels_ad(), fonts);
        let landscape = build((1920, 1080), SafeAreaGuides::broadcast_title_safe(), fonts);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/layout.rs
        self.portrait.set_time(seconds);
        self.landscape.set_time(seconds);
        let p = part(&self.frame, 64.0, 140.0, 270.0, 480.0, width, height);
        let l = part(&self.frame, 440.0, 140.0, 784.0, 441.0, width, height);
        self.portrait.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(p), ..Default::default() });
        self.landscape.render_with(scene, width, height, &SessionRenderOptions { include_background: true, target: Some(l), ..Default::default() });
```

**Watch for.**
- A negative `fraction_y` moves up from a bottom anchor; a negative `offset_x`
  moves left from a right anchor.
- `LayoutReference::Frame` places against the whole frame instead of the safe
  rectangle.

**See also.** "Preview safe-area guides over a frame and list what reaches into
the unsafe zones"; "Add elements once with time windows and let the time decide
what exists" in BLUEPRINTS-Animation-SessionsLayersAndTime.md (AnimatedShape);
the AGENT-README sections THE ANIMATION MODEL (LAYOUT) and SAFE AREAS.

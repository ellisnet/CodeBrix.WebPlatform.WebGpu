# CodeBrix.WebPlatform.WebGpu Blueprints: Lighting and effects

These recipes cover how the graphics library lights and finishes a 3D scene in
the graphics frontend of the GraphicsDemo sample: the context's default
environment and sky, image-based light from a procedural sky or from an HDR
panorama the backend serves only when it is chosen, a panorama made in code,
the skybox drawn between the opaque and the blended parts, rendering through
an HDR target and tone mapping into the canvas with the operator and exposure
chosen from plain HTML controls, and rendering options switched by query
parameters. Then point lights and spotlights, a light carried by a moving bone
of an animated model, and sun and spotlight shadows.

The effects recipes give each instance its own tint, fade, glow and visible
parts, mark a region with small glows, add bloom on the HDR path, draw a glass
copy of a model in two translucent passes and switch 4x multisampling on and
off while the page runs. GPU particle systems run on the canvas clock and
burst where the visitor clicks. The water recipes simulate a pool and draw it
with the water renderer, set its look, rain and an island, stir it with the
pointer, and draw open-water waves from the wind with an object floating on
them and a wake behind a swimmer.

Reach for this file once a scene draws and you want it to look right, or when
you need one of these effects in a scene of your own.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Light a model with the context's default environment and sky](#light-a-model-with-the-contexts-default-environment-and-sky)
- [Light a scene with image-based light from a procedural sky](#light-a-scene-with-image-based-light-from-a-procedural-sky)
- [Light a scene from an HDR panorama the backend serves, fetched only when chosen](#light-a-scene-from-an-hdr-panorama-the-backend-serves-fetched-only-when-chosen)
- [Make an HDR panorama in code and draw it as the background](#make-an-hdr-panorama-in-code-and-draw-it-as-the-background)
- [Draw the skybox between the opaque and the blended parts](#draw-the-skybox-between-the-opaque-and-the-blended-parts)
- [Render through an HDR target and tone map into the canvas](#render-through-an-hdr-target-and-tone-map-into-the-canvas)
- [Choose the tone-map operator and exposure from plain HTML controls](#choose-the-tone-map-operator-and-exposure-from-plain-html-controls)
- [Turn rendering options on and off with query parameters](#turn-rendering-options-on-and-off-with-query-parameters)
- [Light a scene with point lights and spotlights](#light-a-scene-with-point-lights-and-spotlights)
- [Attach a light to a moving bone of an animated model](#attach-a-light-to-a-moving-bone-of-an-animated-model)
- [Cast sun shadows over a region and spotlight shadows](#cast-sun-shadows-over-a-region-and-spotlight-shadows)
- [Give each instance its own tint, fade, glow and visible parts](#give-each-instance-its-own-tint-fade-glow-and-visible-parts)
- [Mark a region in 3D with small glows](#mark-a-region-in-3d-with-small-glows)
- [Add glows in the 3D scene and bloom on the HDR path](#add-glows-in-the-3d-scene-and-bloom-on-the-hdr-path)
- [Make a glass copy of a model and draw its translucency in two passes](#make-a-glass-copy-of-a-model-and-draw-its-translucency-in-two-passes)
- [Switch anti-aliasing (4x MSAA) on and off while the page runs](#switch-anti-aliasing-4x-msaa-on-and-off-while-the-page-runs)
- [Run GPU particle systems on the canvas clock](#run-gpu-particle-systems-on-the-canvas-clock)
- [Burst particles where the visitor clicks on the ground](#burst-particles-where-the-visitor-clicks-on-the-ground)
- [Simulate a pool of water and draw it with the water renderer](#simulate-a-pool-of-water-and-draw-it-with-the-water-renderer)
- [Set the water's look, rain and an island](#set-the-waters-look-rain-and-an-island)
- [Stir water with the pointer while drags elsewhere still orbit](#stir-water-with-the-pointer-while-drags-elsewhere-still-orbit)
- [Draw open-water waves on a lake from the wind](#draw-open-water-waves-on-a-lake-from-the-wind)
- [Float an object on the waves](#float-an-object-on-the-waves)
- [Leave a wake behind a swimmer on top of open-water waves](#leave-a-wake-behind-a-swimmer-on-top-of-open-water-waves)

## Related blueprints

- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - the meshes, models, cameras and picking these effects are applied to
- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - serving the HDR panorama and the models from the backend
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - compute passes, indirect draws and GPU timing underneath the particles
- [BLUEPRINTS-Animation-WaterRipplesAndReflections.md](BLUEPRINTS-Animation-WaterRipplesAndReflections.md) - water in the 2D animation library
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Environment light, sky and HDR

### Light a model with the context's default environment and sky

**When you want this.** A quick model preview with believable light and a
sky, without configuring an environment.

**The shape.** `SceneLighting::default()` is lit by the context's default
environment (the procedural sky with its sun); the same lighting is handed to
the skybox, drawn between `end_opaque` and `end_blended`, straight into the
canvas frame with the layer's own depth.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
            let lighting = SceneLighting::default();
            let graphics = self.graphics.clone();
            let result: Result<(), codebrix_webgpu_graphics::GraphicsException> = (|| {
                let mut graphics_frame = graphics.begin_canvas_frame(frame, Some(depth));
                let mut pass = graphics_frame.begin_render_pass(None, Some(1.0))?;
                gpu.renderer.begin(&pass, &self.camera, Some(&lighting))?;
                gpu.renderer.draw(&gpu.instance)?;
                // Opaque parts, the sky behind them, then any blended parts over both.
                gpu.renderer.end_opaque(&mut pass)?;
                gpu.skybox.draw(&mut pass, &self.camera, Some(&lighting))?;
                gpu.renderer.end_blended(&mut pass)?;
                Ok(())
            })();
```

**Watch for.** The closure-returning-`Result` pattern (`(|| { ...?; Ok(()) })()`)
lets every fallible call use `?` inside `render`, which itself returns nothing;
the one error is reported afterwards.

### Light a scene with image-based light from a procedural sky

**When you want this.** Outdoor scenes with soft, believable ambient light and
reflections, with no environment file to download.

**The shape.** `graphics.create_procedural_sky(Some(&ProceduralSkyOptions),
Some(&EnvironmentOptions))` bakes an `EnvironmentMap` once on the GPU (sun
direction, zenith/horizon/ground colours, turbidity). A `SceneLighting` takes
it as `environment` together with a directional light along the same sun.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        // The late-morning sky, baked once into an environment: its bright side
        // matches the sun light, its ground half is a dark meadow green.
        let light = &self.scene.lighting;
        let sky_options = ProceduralSkyOptions {
            sun_direction: vec3(&light.sun_direction),
            zenith_color: color(&light.sky_zenith_color),
            horizon_color: color(&light.sky_horizon_color),
            ground_color: color(&light.sky_ground_color),
            turbidity: light.sky_turbidity,
            ..ProceduralSkyOptions::default()
        };
        let started = now_ms();
        let sky = self.graphics.create_procedural_sky(Some(&sky_options), Some(&EnvironmentOptions { label: Some("viewer sky".to_string()), ..EnvironmentOptions::default() })).map_err(|e| e.to_string())?;
        self.environment_build_ms = now_ms() - started;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
            (EnvironmentChoice::ProceduralSky, _) => {
                let lighting = SceneLighting {
                    light_direction: vec3(&light.sun_direction),
                    light_color: color(&light.light_color),
                    light_intensity: light.light_intensity,
                    environment: Some(gpu.sky.clone()),
                    environment_intensity: 1.0,
                    exposure: 1.0,
                    ..SceneLighting::default()
                };
                Some((lighting, "procedural sky".to_string(), gpu.sky.size()))
            }
```

**Watch for.** The CPU time measured around the call is only the recording;
the GPU bakes afterwards.

### Light a scene from an HDR panorama the backend serves, fetched only when chosen

**When you want this.** Interior or studio lighting from a real `.hdr`
panorama - large, so it should be fetched only if the visitor asks for it.

**The shape.** A page signal tracks the bytes (`NotRequested`, `Loading`,
`Loaded`, `Failed`). The switch button starts the fetch the first time
(through the page cache and the generated `small_cathedral_bytes` call). The
layer, on the first frame the bytes are there, calls
`create_environment_from_bytes` (the graphics crate decodes Radiance `.hdr`
itself) and uses it with the sun light off; until then it draws nothing new.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
    let switch_environment = move |_| {
        let next = if environment() == EnvironmentChoice::ProceduralSky { EnvironmentChoice::Cathedral } else { EnvironmentChoice::ProceduralSky };
        if next == EnvironmentChoice::Cathedral && *panorama.peek() == PanoramaBytes::NotRequested {
            // Fetched once, the first time; the layer builds the environment when the bytes are here.
            panorama.set(PanoramaBytes::Loading);
            spawn(async move {
                let result = page_cache::bytes(PANORAMA_KEY, async { environments::small_cathedral_bytes().await.map_err(|error| format!("The panorama could not be read from the backend: {}", error.message())) }).await;
                panorama.set(match result {
                    Ok(bytes) => PanoramaBytes::Loaded(bytes),
                    Err(message) => PanoramaBytes::Failed(message),
                });
            });
        }
        environment.set(next);
    };
```

On a return visit the page starts from what it kept:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
        // The bytes the page kept from an earlier visit, if any.
        panorama: use_signal(|| page_cache::kept_bytes(PANORAMA_KEY).map(PanoramaBytes::Loaded).unwrap_or_default()),
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        if choice == EnvironmentChoice::Cathedral && gpu.cathedral.is_none() && !self.cathedral_failed {
            let PanoramaBytes::Loaded(bytes) = self.controls.panorama.peek().clone() else {
                return None;
            };
            let started = now_ms();
            match self.graphics.create_environment_from_bytes(&bytes, Some(&EnvironmentOptions { label: Some("small cathedral".to_string()), ..EnvironmentOptions::default() })) {
                Ok(environment) => {
                    gpu.cathedral = Some(environment);
                    self.environment_build_ms = now_ms() - started;
                }
                Err(error) => {
                    self.cathedral_failed = true;
                    self.report(format!("The panorama could not be made into an environment: {error}"));
                    return None;
                }
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
            (EnvironmentChoice::Cathedral, Some(cathedral)) => {
                // The panorama carries its own light, so the sun light is off; a little more
                // exposure.
                let lighting = SceneLighting { light_intensity: 0.0, environment: Some(cathedral.clone()), exposure: light.panorama_exposure, ..SceneLighting::default() };
                Some((lighting, "Small Cathedral (HDR panorama)".to_string(), cathedral.size()))
            }
```

**Watch for.** A failed build is remembered (`cathedral_failed`) so the layer
does not try again every frame.

### Make an HDR panorama in code and draw it as the background

**When you want this.** A sky or studio backdrop with no file to download - a
gradient, markers on the horizon, a sun brighter than 1.

**The shape.** Fill a `FloatImage` (equirectangular, linear light, values may
exceed 1), `create_environment(&image, options)` bakes it, a `SceneLighting`
carries it, and the `SkyboxRenderer` draws it.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
pub fn panorama(width: u32, height: u32) -> Result<FloatImage, GraphicsException> {
    let mut image = FloatImage::black(width, height)?;
    for y in 0..height {
        let elevation = (0.5 - (y as f32 + 0.5) / height as f32) * std::f32::consts::PI;
        for x in 0..width {
            let heading = (x as f32 + 0.5) / width as f32;
            let mut color = if elevation >= 0.0 {
                let t = (elevation / std::f32::consts::FRAC_PI_2).sqrt();
                Vec3::new(1.1, 0.55, 0.3).lerp(Vec3::new(0.05, 0.09, 0.3), t)
            } else {
                Vec3::new(0.09, 0.08, 0.07)
            };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
    // The panorama background.
    let environment = graphics.create_environment(&panorama(1024, 512)?, Some(&EnvironmentOptions { label: Some("more panorama".to_string()), ..EnvironmentOptions::default() }))?;
    let lighting = SceneLighting { environment: Some(environment), ..SceneLighting::default() };
    let skybox = graphics.create_skybox_renderer()?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
                    gpu.skybox.draw(&mut pass, camera, Some(&gpu.lighting))?;
```

**Watch for.** Here the skybox is drawn after the opaque bundle and
particles (nothing blended follows); with blended models, draw it between
`end_opaque` and `end_blended`.

### Draw the skybox between the opaque and the blended parts

**When you want this.** The environment is visible behind the models, and
translucent parts still blend over the sky.

**The shape.** In one pass: the model renderer's `end_opaque`, then
`skybox.draw(pass, camera, lighting)` (it tests depth at the far plane and
fills only what nothing opaque covered), then `end_blended`. Without a skybox
the target is cleared to a flat sky colour instead.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
                            gpu.renderer.begin(&pass, &self.camera, Some(lighting))?;
                            for instance in &gpu.instances {
                                gpu.renderer.draw(instance)?;
                            }
                            // Opaque parts, then the sky (it fills only the pixels nothing opaque
                            // covered), then the blended parts over both.
                            gpu.renderer.end_opaque(&mut pass)?;
                            if options.skybox {
                                gpu.skybox.draw(&mut pass, &self.camera, Some(lighting))?;
                            }
                            gpu.renderer.end_blended(&mut pass)?;
```

**Watch for.** Drawn after all models, the skybox would cover every blended
part that has only sky behind it. Clear depth to 1 in the pass.

### Render through an HDR target and tone map into the canvas

**Also seen in.** page_scene.rs, model_layer.rs, demos/kit.rs

**When you want this.** Physically based lighting produces values above 1;
an HDR target and a tone mapper keep highlights and colours believable, with
a choice of curve and an exposure.

**The shape.** `resize` makes an `Rgba16Float` `HeadlessRenderTarget` with its
own depth. Each frame: one pass into the HDR target (`begin_render_pass_to`,
cleared, depth cleared to 1) draws the scene; a second pass on the canvas
frame LOADS and `tone_mapper.apply_in_pass(pass, hdr.color())` maps the whole
target onto it. The operator and exposure are public fields set every frame
from page signals.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
    fn resize(&mut self, _context: &GpuContext, width: u32, height: u32) {
        if self.options.hdr {
            let options = HeadlessTargetOptions { format: wgpu::TextureFormat::Rgba16Float, with_depth: true, depth_format: DEPTH_FORMAT };
            match self.graphics.create_headless_target(width, height, options) {
                Ok(hdr) => self.hdr = Some(hdr),
                Err(error) => self.report(error.to_string()),
            }
        } else {
            match self.graphics.create_depth_texture(width, height, DepthTextureOptions { format: DEPTH_FORMAT, label: Some("viewer depth".to_string()) }) {
                Ok(depth) => self.depth = Some(depth),
                Err(error) => self.report(error.to_string()),
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
                    (Some(hdr), _) if options.hdr => {
                        let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
                        {
                            // The scene into the HDR target: cleared (black under the skybox, the
                            // flat sky without it), its own depth cleared to 1.
                            let clear = if options.skybox { Color4::BLACK } else { flat_sky };
                            let mut pass = graphics_frame.begin_render_pass_to(&hdr.view(), Some(clear), Some(1.0))?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
                        // Then the tone map into the canvas frame (LOAD: a layer never clears).
                        let mut pass = graphics_frame.begin_render_pass(None, None)?;
                        gpu.tone_mapper.apply_in_pass(&mut pass, hdr.color())?;
                        drawn_operator = Some(operator);
                        Ok(())
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
            gpu.tone_mapper.operator = operator;
            gpu.tone_mapper.exposure = exposure;
```

**Watch for.**
- The tone-mapped scene is opaque and covers every layer below it; put 2D
  layers above it, or keep its alpha with `preserve_alpha` (see "Draw 3D
  models on a frameless, transparent canvas over the page's own content" in
  BLUEPRINTS-ScenesAndModels.md).
- On the HDR path `ToneMapper::exposure` is the one control for brightness;
  leave `SceneLighting::exposure` at 1 unless balancing.
- The scene's inner pass is closed in its own block before the canvas pass
  begins.

**See also.** AGENT-README.txt, "IMAGE-BASED LIGHTING, THE SKYBOX, THE HDR
PATH AND TONE MAPPING" ("WHICH EXPOSURE", "THE HDR PATH").

### Choose the tone-map operator and exposure from plain HTML controls

**When you want this.** The visitor picks the tone-mapping curve and the
exposure while the scene runs.

**The shape.** A `select` lists `ToneMapOperator::ALL` by `name()`; a range
input sets an exposure signal (clamped). The layer reads both signals with
`peek()` every frame. Both controls are disabled on the LDR path.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
            label { r#for: "viewer-tone-operator-select", "Tone mapping" }
            select {
                id: "viewer-tone-operator-select",
                class: "{field}",
                disabled: !options.hdr,
                onchange: move |event: Event<FormData>| {
                    if let Some(chosen) = ToneMapOperator::ALL.iter().find(|o| o.name() == event.value()) {
                        operator.set(*chosen);
                    }
                },
                for choice in ToneMapOperator::ALL {
                    option { value: choice.name(), selected: operator() == choice, "{choice.name()}" }
                }
            }
            label { r#for: "viewer-exposure-input", "Exposure" }
            input {
                id: "viewer-exposure-input",
                class: "w-40 accent-sky-400 disabled:opacity-50",
                r#type: "range",
                min: "0.25",
                max: "4",
                step: "0.05",
                disabled: !options.hdr,
                value: "{exposure()}",
                oninput: move |event: Event<FormData>| {
                    if let Ok(value) = event.value().parse::<f32>() {
                        exposure.set(value.clamp(0.25, 4.0));
                    }
                },
            }
```

The page's control signals travel to the layer as one `Copy` struct:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
/// What the page's controls set, read by the layer every frame.
#[derive(Clone, Copy)]
pub struct ViewerControls {
    /// The environment to light with.
    pub environment: Signal<EnvironmentChoice>,
    /// The panorama's bytes once fetched.
    pub panorama: Signal<PanoramaBytes>,
    /// The tone mapper's curve.
    pub operator: Signal<ToneMapOperator>,
    /// The tone mapper's exposure.
    pub exposure: Signal<f32>,
    /// Each increase starts the auto-orbit again.
    pub resume_requests: Signal<u64>,
}
```

### Turn rendering options on and off with query parameters

**When you want this.** Rendering choices (skip the HDR path, skip the
skybox) should be page switches a link can set - for comparing paths, for
tests, for low-end devices.

**The shape.** A function reads `window.location.search` once (in `use_hook`)
into an options struct the layer gets at construction; `resize` and `render`
choose the path from it. The page links to each combination.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
/// The viewer's switches from the page's query string: `?ldr`, `?no-skybox` (names alone or with
/// a value, separated by `&`).
fn options_from_query() -> ViewerOptions {
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    let names: Vec<String> = search.trim_start_matches('?').split('&').map(|pair| pair.split('=').next().unwrap_or("").to_ascii_lowercase()).collect();
    ViewerOptions { hdr: !names.iter().any(|n| n == "ldr"), skybox: !names.iter().any(|n| n == "no-skybox") }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
    let options = use_hook(options_from_query);
```

The LDR path draws straight into the canvas with a depth texture of its own;
the host's clear colour is the flat sky, converted to linear light:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
                    (_, Some(depth)) if !options.hdr => {
                        let mut graphics_frame = graphics.begin_canvas_frame(frame, Some(depth));
                        // None: LOAD the colour the host drew (its clear is the flat sky);
                        // Some(1.0): clear OUR depth.
                        let mut pass = graphics_frame.begin_render_pass(None, Some(1.0))?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
/// An sRGB byte as linear light.
pub fn srgb_to_linear(byte: i32) -> f32 {
    let c = byte as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
    let clear = wgpu::Color { r: srgb_to_linear(light.sky_red) as f64, g: srgb_to_linear(light.sky_green) as f64, b: srgb_to_linear(light.sky_blue) as f64, a: 1.0 };
```

**Watch for.** `clear_color` is linear (and premultiplied): a colour written
as sRGB bytes must be converted, or it comes out too bright.

## Lights and shadows

### Light a scene with point lights and spotlights

**When you want this.** Lamps, torches, a stage spotlight: local lights that
fall off smoothly at their range, at dusk or indoors.

**The shape.** Each frame the demo builds a fresh `SceneLighting` (here a dim
sky and a weak key light from `dim_lighting`) and pushes
`PointLight::new(position, colour, intensity, range).into()` and
`SpotLight::new(position, direction, colour, intensity, range, inner, outer).into()`
onto `local_lights`. The `ModelRenderer` shades at most
`SceneLighting::MAX_LOCAL_LIGHTS` of them, choosing those that matter most to
the view.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lights.rs
        let mut lighting = dim_lighting(frame.environment, 0.12, 0.05, Vec3::new(-0.3, -1.0, -0.2));
        let count = (settings.get("lamps").round() as usize).min(self.posts.len());
        let intensity = settings.get("lamp-intensity");
        let range = settings.get("lamp-range");
        for (i, post) in self.posts.iter().take(count).enumerate() {
            let wobble = if settings.on("moving") && i % 4 == 0 { Vec3::new((t * 0.7 + i as f32).sin(), 0.0, (t * 0.7 + i as f32).cos()) } else { Vec3::ZERO };
            let (r, g, b) = LAMP_COLORS[i % LAMP_COLORS.len()];
            lighting.local_lights.push(PointLight::new(*post + Vec3::new(0.0, 1.6, 0.0) + wobble, Color4::new(r, g, b, 1.0), intensity, range).into());
        }
        if settings.on("spot") {
            let outer = settings.get("spot-outer").to_radians();
            let inner = settings.get("spot-inner").to_radians().min(outer);
            lighting.local_lights.push(SpotLight::new(Vec3::new(0.0, 7.0, 0.0), Vec3::NEG_Y, Color4::new(1.0, 0.95, 0.85, 1.0), 120.0, 12.0, inner, outer).into());
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// The scene lighting of a dim scene: the procedural sky at `environment` strength and a weak
/// key light from `direction` at `sun`.
pub fn dim_lighting(environment: &EnvironmentMap, environment_intensity: f32, sun: f32, direction: Vec3) -> SceneLighting {
    SceneLighting { environment: Some(environment.clone()), environment_intensity, light_intensity: sun, light_direction: direction.normalize(), ..SceneLighting::default() }
}
```

The renderer reports how many it shaded in its frame stats:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lights.rs
        // The renderer's own count of the local lights it shaded in this frame (its choice).
        let shaded = self.stats().local_lights;
        out.push(Readout::new("given", "Local lights given (lamps, spot, hand lamp)", self.given));
        out.push(Readout::new("reaching", "Lit and reaching the view", self.reaching));
        out.push(Readout::new("shaded", "Shaded this frame (the renderer's own count, at most 16)", shaded));
        out.push(Readout::new("skipped", "Skipped this frame", self.given - shaded));
        out.push(Readout::new("ceiling", "The renderer's ceiling", SceneLighting::MAX_LOCAL_LIGHTS));
```

**Watch for.**
- Above the ceiling the renderer shades the lights that matter most to the
  view (brightest for their distance from the camera, among those whose reach
  is in view): far lamps go dark, never one next to the camera.
- The spotlight's inner angle must not exceed its outer one (clamped above).

### Attach a light to a moving bone of an animated model

**When you want this.** A character carries a lamp or torch; the light must
follow its hand through the walk cycle.

**The shape.** After posing the instance for the frame, read
`instance.get_node_world_matrix_named("arm-right")`, transform the origin by
it, and place a point light there.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lights.rs
        // The archer walks a circle round the chest, its clip on the frame's time.
        let (at, yaw) = on_circle(Vec3::ZERO, 3.0, 0.35 * t);
        let archer = &mut self.instances[self.archer];
        archer.world = world(2.0, yaw, at);
        archer.animation().update_to(frame.time);
        self.hand = archer.get_node_world_matrix_named("arm-right").map(|m| m.transform_point3(Vec3::ZERO) + Vec3::new(0.0, 0.25, 0.0));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lights.rs
        if settings.on("hand-lamp") {
            if let Some(hand) = self.hand {
                lighting.local_lights.push(PointLight::new(hand, Color4::new(0.3, 0.9, 1.0, 1.0), 4.0, 5.0).into());
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// A circling path: the position at `angle` on a circle of `radius` round `center`, and the
/// rotation about Y that faces along the path (for a model whose front is +Z).
pub fn on_circle(center: Vec3, radius: f32, angle: f32) -> (Vec3, f32) {
    (center + Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius), -angle)
}
```

**Watch for.** Set the world matrix and pose the animation before reading the
node matrix, or the light lags a frame behind.

### Cast sun shadows over a region and spotlight shadows

**When you want this.** Objects ground themselves with shadows from the sun,
and spotlights cast their own.

**The shape.** `SceneLighting::sun_shadows` takes `SunShadowSettings`, built
from `SunShadowSettings::covering(min, max)` (the box the shadow map covers)
with a map size, softness (samples) and strength. `spot_shadows` takes
`SpotShadowSettings`; each `SpotLight` opts in with `.with_shadows(true)`.
Per instance, `casts_shadows` and `receives_shadows` switch participation.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/shadows.rs
        // The sun from the azimuth and elevation: light_direction is the way the light travels.
        let (azimuth, elevation) = (settings.get("sun-azimuth").to_radians(), settings.get("sun-elevation").to_radians());
        let towards_sun = Vec3::new(azimuth.sin() * elevation.cos(), elevation.sin(), azimuth.cos() * elevation.cos());
        let mut lighting = dim_lighting(frame.environment, 0.45, 2.2, -towards_sun);
        self.region = if settings.get("region") >= 0.5 { (MIDDLE_MIN, MIDDLE_MAX) } else { (SCENE_MIN, SCENE_MAX) };
        let size = map_size(settings.get("map-size"));
        let softness = settings.get("softness") as u32;
        let strength = settings.get("strength");
        lighting.sun_shadows = SunShadowSettings { enabled: settings.on("sun-shadows"), map_size: size, softness, strength, ..SunShadowSettings::covering(self.region.0, self.region.1) };
        self.spots = settings.get("spots").round() as usize;
        let spot_size = map_size(settings.get("spot-map-size"));
        lighting.spot_shadows = SpotShadowSettings { map_size: spot_size, softness, strength };
        for i in 0..self.spots {
            let angle = i as f32 / 6.0 * std::f32::consts::TAU + 0.3 * t;
            let rig = Vec3::new(1.0, 0.0, 2.0) + Vec3::new(angle.cos() * 4.0, 6.0, angle.sin() * 4.0);
            let aim = Vec3::new(1.0, 0.0, 2.0) + 0.6 * Vec3::new((t * 0.5 + i as f32).sin(), 0.0, (t * 0.5 + i as f32).cos());
            let (r, g, b) = SPOT_COLORS[i];
            let spot = SpotLight::new(rig, aim - rig, Color4::new(r, g, b, 1.0), 30.0, 15.0, 12f32.to_radians(), 22f32.to_radians()).with_shadows(true);
            lighting.local_lights.push(spot.into());
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/shadows.rs
        let ground = kit.ground()?;
        let mut instances = vec![ground.create_instance()];
        // The ground receives, but casts nothing (it is under everything).
        instances[0].casts_shadows = false;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/shadows.rs
fn map_size(value: f32) -> ShadowMapSize {
    if value >= 4096.0 {
        ShadowMapSize::Size4096
    } else if value >= 2048.0 {
        ShadowMapSize::Size2048
    } else {
        ShadowMapSize::Size1024
    }
}
```

**Watch for.**
- `light_direction` is the way the light TRAVELS: the negative of the
  direction towards the sun.
- At most `SceneLighting::MAX_SHADOWED_SPOTLIGHTS` spotlights get shadows; the
  others still light, without shadows.
- Each shadow pass culls against its own light's volume, so an object behind
  the camera (culled for the camera) still casts into view.
- A skinned model casts in its current pose.
- The renderer's bias constants are fixed and private (the module comment
  names them); memory grows with the square of the map size.
- `frame_stats()` reports `shadow_passes` and `shadow_draw_calls`.

## Glow, translucency and anti-aliasing

### Give each instance its own tint, fade, glow and visible parts

**When you want this.** Many instances of one model, each looking a little
different: a team colour, a fading ghost, a glowing pick-up, a hidden part.

**The shape.** Per-instance fields: `tint` (a colour multiplier), `alpha`
(below 1 draws every part among the blended ones), `emissive_strength` (scales
the material's emissive; the model copy here has its emissive set to its own
colour map), `visible`, and `set_node_visible_named(name, shown)` which
returns whether the node exists.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/translucency.rs
        let glowing_fox = kit.changed("fox", |model| {
            let material = model.material_mut(Some(0))?;
            material.emissive_texture = material.base_color_texture.clone();
            material.emissive_factor = Vec3::ONE;
            Ok(())
        })?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/translucency.rs
        let (second, fourth, fifth) = (self.foxes[1], self.foxes[3], self.foxes[4]);
        self.instances[second].tint = tint;
        self.instances[fourth].alpha = self.fade;
        self.instances[fifth].emissive_strength = settings.get("emissive");
        self.lid_found = self.instances[self.chest].set_node_visible_named("lid", settings.on("lid"));
        let tails = settings.on("tails");
        self.tails_found = 0;
        for &index in &self.foxes {
            if self.instances[index].set_node_visible_named("tail", tails) {
                self.tails_found += 1;
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/translucency.rs
        for (k, (_, scale, lift)) in GLASS.iter().enumerate() {
            let left = &mut self.instances[self.left_glass[k]];
            left.world = world(*scale, turn, Vec3::new(-2.2, *lift, -0.5));
            left.visible = k == chosen;
```

**Watch for.** The emissive copy's instances start with
`emissive_strength = 0.0` so only the chosen one glows.

### Mark a region in 3D with small glows

**When you want this.** Debug or highlight geometry in the scene - a box's
edges, a camera's position - with points of light.

**The shape.** A `GlowLayer` (`graphics.create_glow_layer()`) draws `Glow`s
between `begin(pass, camera, time)` and `end(pass)`, after the models in the
same pass. `Glow::new(position, radius, colour, intensity)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/shadows.rs
        if self.show_region {
            if let Some(glows) = self.glows.as_mut() {
                glows.begin(pass, context.camera, context.time)?;
                let (min, max) = self.region;
                for glow in box_outline(min, max) {
                    glows.add(&glow);
                }
                glows.end(pass)?;
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/shadows.rs
/// Small glows along the twelve edges of a box, one a metre.
fn box_outline(min: Vec3, max: Vec3) -> Vec<Glow> {
    let corners: Vec<Vec3> = (0..8).map(|i| Vec3::new(if i & 1 == 0 { min.x } else { max.x }, if i & 2 == 0 { min.y } else { max.y }, if i & 4 == 0 { min.z } else { max.z })).collect();
    let mut glows = Vec::new();
    for a in 0..8usize {
        for bit in [1usize, 2, 4] {
            if a & bit == 0 {
                let (from, to) = (corners[a], corners[a | bit]);
                let steps = (from.distance(to).ceil() as usize).max(1);
                for s in 0..=steps {
                    glows.push(Glow::new(from.lerp(to, s as f32 / steps as f32), 0.35, Vec3::new(1.0, 0.85, 0.2), 3.0));
                }
            }
        }
    }
    glows
}
```

### Add glows in the 3D scene and bloom on the HDR path

**When you want this.** Night scenes, magic, fireflies, lamps: soft additive
lights drawn in the scene, and a halo where the picture is brightest.

**The shape.** A `GlowLayer` takes a list of `Glow`s each frame (any number in
one instanced draw), optionally pulsing (`with_pulse(GlowPulse { rate, depth,
phase })`, worked out on the GPU from the frame's time). A `BloomRenderer`
runs after the scene pass on the HDR texture (`bloom.apply(frame, scene)`),
before tone mapping; `BloomSettings` sets threshold, soft knee, intensity and
radius (levels). Emissive models (a copy with emissive set to its colour map)
feed the bloom.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/glow.rs
        let pulse = |phase: f32| GlowPulse { rate: settings.get("pulse-rate"), depth: settings.get("pulse-depth"), phase };
        let mut glows = Vec::new();
        for i in 0..8 {
            glows.push(Glow::new(Vec3::new(i as f32 * 1.4 - 4.9, 0.35, -3.0), 0.5 * size, Vec3::new(0.3, 0.6, 1.0), intensity).with_pulse(pulse(i as f32 / 8.0)));
        }
        glows.push(Glow::new(Vec3::new(0.0, 0.9, 0.0), 2.2 * size, Vec3::new(1.0, 0.6, 0.25), intensity * 0.8).with_pulse(GlowPulse { rate: 0.7, depth: 0.35, phase: 0.0 }));
        // A glow on each wing tip of the Avian, from the nodes' current world matrices.
        let bird = &self.instances[self.avian];
        self.wing_tips = 0;
        for name in ["wing-tip-left", "wing-tip-right"] {
            if let Some(matrix) = bird.get_node_world_matrix_named(name) {
                glows.push(Glow::new(matrix.transform_point3(Vec3::ZERO), 0.45 * size, Vec3::new(1.0, 0.95, 0.6), intensity * 1.2));
                self.wing_tips += 1;
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/glow.rs
        self.bloom_on = settings.on("bloom");
        if let Some(bloom) = self.bloom.as_mut() {
            bloom.settings = BloomSettings { threshold: settings.get("threshold"), soft_knee: settings.get("knee"), intensity: settings.get("bloom-intensity"), radius: settings.get("radius").round() as u32 };
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/glow.rs
    fn draw(&mut self, pass: &mut RenderPass<'_>, context: &mut DrawContext<'_>) -> Result<(), GraphicsException> {
        if let Some(renderer) = self.renderer.as_mut() {
            draw_models(renderer, &self.instances, pass, context, &self.lighting)?;
        }
        if let Some(glows) = self.glows.as_mut() {
            glows.begin(pass, context.camera, context.time)?;
            glows.add_all(&self.frame_glows);
            glows.end(pass)?;
        }
        Ok(())
    }

    fn after_scene(&mut self, frame: &mut GraphicsFrame<'_>, scene: &GpuTexture, _settings: &Settings) -> Result<(), GraphicsException> {
        match self.bloom.as_mut() {
            Some(bloom) if self.bloom_on => bloom.apply(frame, scene),
            _ => Ok(()),
        }
    }
```

**Watch for.**
- Pass the clock's time to `glows.begin`: pulses freeze when the clock is
  paused.
- Bloom reads the HDR target before tone mapping; `ToneMapper::exposure`
  changes nothing about what blooms.
- `last_glow_count()`, `last_draw_call_count()` and the bloom's
  `last_level_count()` are the read-outs.

### Make a glass copy of a model and draw its translucency in two passes

**When you want this.** A see-through object (glass, ice, a ghost) whose far
side must show evenly through its near side from every angle.

**The shape.** Make a separate copy of the model and, while it is the only
handle, edit its material through `model.material_mut(Some(0))`: alpha mode
`Blend`, base colour alpha 0.4, double-sided. The `ModelRenderer`'s
`set_two_pass_double_sided(true)` (the default) draws back faces first, then
front faces; off, both faces are drawn in triangle order.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/translucency.rs
        let glass = |name: &str, kit: &mut Kit<'_>| {
            kit.changed(name, |model| {
                let material = model.material_mut(Some(0))?;
                material.alpha_mode = MaterialAlphaMode::Blend;
                material.base_color_factor.w = 0.4;
                material.double_sided = true;
                Ok(())
            })
        };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/translucency.rs
        if let Some(left) = self.left.as_mut() {
            left.set_two_pass_double_sided(settings.on("two-pass-left"));
        }
        if let Some(right) = self.right.as_mut() {
            right.set_two_pass_double_sided(settings.on("two-pass-right"));
        }
```

Two renderers can share one pass, as long as both finish their opaque halves
before the sky and their blended halves after it:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/translucency.rs
        // Two renderers in one pass: both queue, both draw their opaque parts, the sky, then both
        // draw their blended parts (the two glass barrels do not overlap on screen).
        left.begin(pass, context.camera, Some(&self.lighting))?;
        for instance in &self.instances {
            left.draw(instance)?;
        }
        right.begin(pass, context.camera, Some(&self.lighting))?;
        for instance in &self.right_instances {
            right.draw(instance)?;
        }
        left.end_opaque(pass)?;
        right.end_opaque(pass)?;
        context.skybox.draw(pass, context.camera, Some(&self.lighting))?;
        left.end_blended(pass)?;
        right.end_blended(pass)
```

**Watch for.** Two separate renderers' blended parts are not sorted against
each other; the sample keeps the two glass models apart on screen.

### Switch anti-aliasing (4x MSAA) on and off while the page runs

**When you want this.** Smooth the stair-stepping and shimmer of thin,
high-contrast edges (fences, far trunks, the horizon), with a setting the
visitor can change live.

**The shape.** Multisampling is the TARGET's setting: 1 or 4 samples, changed
between any two frames, with each count's buffers made once and kept. On the
HDR path, `hdr.set_sample_count(n)` on the `HeadlessRenderTarget` (its
`color()` is always the resolved single-sampled texture, which bloom and the
tone mapper read). On the direct path, a `CanvasFrameTarget` the layer keeps
(`create_canvas_frame_target`, `set_sample_count`), drawn into with
`begin_canvas_frame_on`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
            let samples = gpu.demo.sample_count(&settings);
            let direct = gpu.demo.direct_to_canvas(&settings);
            if direct {
                if self.canvas_target.is_none() {
                    match graphics.create_canvas_frame_target(CanvasFrameTargetOptions { sample_count: samples, depth_format: Some(self.kind.depth_format()) }) {
                        Ok(target) => self.canvas_target = Some(target),
                        Err(error) => failures.push(error.to_string()),
                    }
                }
                if let Some(target) = self.canvas_target.as_mut() {
                    if let Err(error) = target.set_sample_count(samples) {
                        failures.push(error.to_string());
                    }
                }
            } else {
                if let Err(error) = hdr.set_sample_count(samples) {
                    failures.push(error.to_string());
                }
```

The direct path draws straight into the canvas over the layers below:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
                if let (true, Some(target)) = (direct, canvas_target) {
                    // THE DIRECT PATH: the scene straight into the canvas (loading what the layers
                    // below drew, clearing the target's own depth), 1 or 4 samples per pixel.
                    let mut graphics_frame = graphics.begin_canvas_frame_on(frame, target)?;
                    {
                        let options = RenderPassOptions { timestamps: gpu.timer.as_mut().and_then(|t| t.pass("scene")), ..RenderPassOptions::default() };
                        let mut pass = graphics_frame.begin_render_pass_with_options(None, None, Some(1.0), &options)?;
                        let mut context = DrawContext { camera, skybox: &mut gpu.skybox, time };
                        gpu.demo.draw(&mut pass, &mut context)?;
                    }
```

The demo only answers how many samples and which path:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/antialiasing.rs
    fn sample_count(&self, settings: &Settings) -> u32 {
        if settings.get("aa") >= 2.0 { 4 } else { 1 }
    }

    fn direct_to_canvas(&self, settings: &Settings) -> bool {
        settings.get("path") >= 0.5
    }
```

**Watch for.**
- Only 1 and 4 are allowed; anything else is refused with a message.
- With 4 samples on the HDR path, bloom must come after the target's LAST
  scene pass (a later pass's resolve would overwrite it), and very bright
  edges stay slightly rough because the resolve averages before tone mapping.
- With 4 samples on a canvas layer, a blend that reads what lies below
  (Multiply) sees the layer's own transparent start, not the layers below.
- `buffer_sets_made()` on a `CanvasFrameTarget` shows that switching back to
  a count used before makes nothing new.
- A pipeline of your own must be built with the target's sample count
  (`with_sample_count(formats.sample_count)`).

**See also.** AGENT-README.txt, "ANTI-ALIASING: MULTISAMPLING PER TARGET".

## Particles

### Run GPU particle systems on the canvas clock

**When you want this.** Sparks, mist, explosions: thousands of particles
simulated on the GPU, depth-tested against the scene, frozen when the clock
pauses and slowed when it slows.

**The shape.** `graphics.create_particle_system(&ParticleSystemOptions {
capacity, seed, blend, .. })` makes a system with an `emitter` (shape, rate,
spread, speeds, lifetimes, position or `place(matrix)`) and `settings`
(acceleration, drag, intensity, size, colour and opacity at birth and death,
fade). Each frame `system.update(frame, delta)` records its compute step
before the scene pass, and `system.draw(pass, camera)` draws it in the scene
pass after the models.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
        let mut sparks = graphics.create_particle_system(&ParticleSystemOptions { capacity: 4096, seed: 7, ..ParticleSystemOptions::default() }).map_err(|e| e.to_string())?;
        sparks.emitter.shape = EmitterShape::Cone { radius: 0.05, angle: 0.35 };
        sparks.emitter.speed_min = 2.0;
        sparks.emitter.speed_max = 4.0;
        sparks.settings = ParticleSettings { acceleration: Vec3::new(0.0, -9.81, 0.0), drag: 0.4, intensity: 4.0, size_at_birth: 0.08, size_at_death: 0.03, ..ParticleSettings::default() };
        let mut mist = graphics.create_particle_system(&ParticleSystemOptions { capacity: 2048, seed: 3, blend: GlowBlend::Transparent, ..ParticleSystemOptions::default() }).map_err(|e| e.to_string())?;
        mist.emitter.shape = EmitterShape::Box { half_extents: Vec3::new(4.0, 0.15, 4.0) };
        mist.emitter.position = Vec3::new(0.0, 0.3, 0.0);
        mist.emitter.rate = 60.0;
        mist.emitter.spread = 1.2;
        mist.emitter.speed_min = 0.05;
        mist.emitter.speed_max = 0.2;
        mist.emitter.lifetime_min = 4.0;
        mist.emitter.lifetime_max = 6.0;
        mist.settings = ParticleSettings { size_at_birth: 0.6, size_at_death: 2.2, color_at_birth: Vec3::new(0.55, 0.6, 0.7), color_at_death: Vec3::new(0.45, 0.5, 0.6), opacity_at_birth: 0.3, opacity_at_death: 0.0, fade_out: 0.5, ..ParticleSettings::default() };
```

A moving emitter is placed every frame; spawns are spread along its path:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
        if let Some(sparks) = self.sparks.as_mut() {
            let system = &mut sparks.system;
            system.emitter.place(Mat4::from_translation(Vec3::new((t.cos() * 2.5) as f32, 0.6, (t.sin() * 2.5) as f32)));
            system.emitter.rate = settings.get("rate");
            system.emitter.shape = EmitterShape::Cone { radius: 0.05, angle: settings.get("angle") };
            system.settings.acceleration = Vec3::new(0.0, -settings.get("gravity"), 0.0);
            system.settings.drag = settings.get("drag");
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
    fn before_scene(&mut self, frame: &mut GraphicsFrame<'_>, delta: f64, _settings: &Settings) -> Result<(), GraphicsException> {
        for tracked in [self.sparks.as_mut(), self.mist.as_mut(), self.bursts.as_mut()].into_iter().flatten() {
            if self.reset_now {
                tracked.system.reset(frame)?;
            }
        }
        self.reset_now = false;
        if let Some(sparks) = self.sparks.as_mut() {
            sparks.system.update(frame, delta)?;
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
    fn draw(&mut self, pass: &mut RenderPass<'_>, context: &mut DrawContext<'_>) -> Result<(), GraphicsException> {
        if let Some(renderer) = self.renderer.as_mut() {
            draw_models(renderer, &self.instances, pass, context, &self.lighting)?;
        }
        if self.mist_on {
            if let Some(mist) = self.mist.as_mut() {
                mist.system.draw(pass, context.camera)?;
            }
        }
        for tracked in [self.sparks.as_mut(), self.bursts.as_mut()].into_iter().flatten() {
            tracked.system.draw(pass, context.camera)?;
        }
        Ok(())
    }
```

**Watch for.**
- Each step takes the frame's `delta` (0 while paused: nothing moves, nothing
  spawns).
- Transparent particles (`GlowBlend::Transparent`) are not sorted: they
  overlap in buffer order.
- The live count is not read back from the GPU: `alive_at_most()`,
  `spawned_count()` and `simulated_time()` are worked out on the CPU.
- An intensity above 1 makes additive particles bloom on the HDR path.

### Burst particles where the visitor clicks on the ground

**When you want this.** Click to cause an effect at a point in the world,
while a drag still orbits the camera.

**The shape.** A burst system has `rate` 0. `PointerDown` (primary button, no
Shift) remembers the place; a `PointerUp` within a few pixels of it is a click,
not a drag: the ground point under it becomes the pending burst place. The
emitter is moved there first and bursts on the NEXT step (with a non-zero
delta), so the burst is not smeared along the emitter's path. The demo's
`input` returns false, so the orbit controller still sees every event.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
    fn input(&mut self, input: &CanvasInput, camera: &Camera, css: (f32, f32)) -> bool {
        match input {
            CanvasInput::PointerDown { x, y, button: PointerButton::Primary, modifiers, .. } if !modifiers.shift => {
                self.pressed_at = Some((*x, *y));
                false
            }
            CanvasInput::PointerUp { x, y, cancelled, .. } => {
                // A click (not a drag, and not a pointer the browser cancelled): burst where the
                // pointer meets the ground.
                if let Some((x0, y0)) = self.pressed_at.take() {
                    if !*cancelled && (x - x0).abs() < 4.0 && (y - y0).abs() < 4.0 {
                        if let Some(point) = ground_point(camera, *x as f32, *y as f32, css) {
                            self.pending = Some(point + Vec3::new(0.0, 0.2, 0.0));
                            self.clicks += 1;
                        }
                    }
                }
                false
            }
            _ => false,
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
        // A burst goes where the emitter IS: move it first, burst at the next step (spawns are
        // spread along the emitter's path since its last step, so moving and bursting in one step
        // would draw a line of sparks from the old place to the new one).
        if let (Some(at), Some(bursts)) = (self.pending.take(), self.bursts.as_mut()) {
            bursts.system.emitter.position = at;
            self.burst_next = true;
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
        if let Some(bursts) = self.bursts.as_mut() {
            bursts.system.update(frame, delta)?;
            if self.burst_next && delta > 0.0 {
                bursts.system.burst(BURST);
                self.burst_next = false;
            }
        }
```

A page button drives the same path by its press count:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/particles.rs
        if settings.get("burst") != self.burst_presses {
            self.burst_presses = settings.get("burst");
            self.pending = Some(Vec3::new(0.0, 0.6, 0.0));
        }
```

**Watch for.** A release with `cancelled` set (the browser took the pointer
away) is never a click: the arm still clears the remembered press, but bursts
nothing. "Pick the model under the pointer with a ray" in
BLUEPRINTS-ScenesAndModels.md uses the same test.

**See also.** "Treat a cancelled pointer as no click" in
BLUEPRINTS-DrawingAndShaders.md.

## Water

### Simulate a pool of water and draw it with the water renderer

**When you want this.** A pool, pond or fountain whose surface ripples,
refracts the floor, tints with depth, shows caustics, reflects the sky and
glints in the sun.

**The shape.** A `WaveField` (`graphics.create_wave_field(&WaveFieldOptions)`)
simulates the heights on the GPU; a `WaterSurface` (centre, size, grid,
`field: Some(WaterField::of(&field))`, a `WaterLook`) describes the surface;
a `WaterRenderer` draws it. The water reads the scene behind it, so it needs
the HDR path with a `Depth32Float` depth, and a frame in this order: the
field's `update` before the scene; pass A (the solid scene, `end_opaque`, the
sky); `capture_scene` outside any pass; pass B loading colour and depth (the
water, then `end_blended`); bloom; tone mapping.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        // THE WATER: a field over the whole pool, its picture on the surface.
        let options = WaveFieldOptions { columns: FIELD_GRID.0, rows: FIELD_GRID.1, size: POOL_SIZE, wave_speed: 1.9, damping: 0.66, edge: WaveEdge::Reflect, steps_per_second: STEPS_PER_SECOND, max_steps_per_frame: 8, label: Some("pond".to_string()) };
        let field = graphics.create_wave_field(&options).map_err(e)?;
        self.surface = WaterSurface { center: Vec3::ZERO, size: POOL_SIZE, grid: 192, field: Some(WaterField::of(&field)), ..WaterSurface::default() };
        self.field = Some(field);
        self.water = Some(graphics.create_water_renderer().map_err(e)?);
```

The shell gives water demos a `Depth32Float` HDR target:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
    /// The depth format of the demo's HDR target: `Depth32Float` for the water demos (the water
    /// renderer's scene capture reads only that), the shell's [`DEPTH_FORMAT`] for the others.
    fn depth_format(self) -> wgpu::TextureFormat {
        match self {
            DemoKind::WaterPond | DemoKind::WaterLake => wgpu::TextureFormat::Depth32Float,
            _ => DEPTH_FORMAT,
        }
    }
```

The field steps before the scene pass, on the clock's delta:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
    fn before_scene(&mut self, frame: &mut GraphicsFrame<'_>, delta: f64, settings: &Settings) -> Result<(), GraphicsException> {
        let Some(field) = self.field.as_mut() else { return Ok(()) };
        let presses = settings.get("calm");
        if presses != self.calm_presses {
            self.calm_presses = presses;
            field.reset(frame)?;
            self.calms += 1;
        }
        field.update(frame, delta)
    }
```

Pass A ends with the opaque parts and the sky (the blended parts wait for
pass B):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        models.begin(pass, context.camera, Some(&self.lighting))?;
        for instance in &self.instances {
            models.draw(instance)?;
        }
        if let (Some(island), Some(true)) = (self.island.as_ref(), self.island_on) {
            models.draw(island)?;
        }
        models.end_opaque(pass)?;
        context.skybox.draw(pass, context.camera, Some(&self.lighting))
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
    fn water_pass(&mut self, frame: &mut GraphicsFrame<'_>, hdr: &HeadlessRenderTarget, options: &RenderPassOptions, context: &mut DrawContext<'_>) -> Result<(), GraphicsException> {
        let (Some(water), Some(models)) = (self.water.as_mut(), self.models.as_mut()) else { return Ok(()) };
        let sun = models.sun_shadow_map();
        water.capture_scene(frame, hdr)?;
        // PASS B: loads colour and depth; the water, then the blended parts of the same pair.
        let mut pass = frame.begin_render_pass_with_options(Some(&hdr.view()), None, None, options)?;
        water.draw(&mut pass, &WaterFrame { camera: context.camera, lighting: Some(&self.lighting), time: context.time, sun_shadow: sun.as_ref() }, &self.surface)?;
        models.end_blended(&mut pass)
    }
```

**Watch for.**
- The water needs the offscreen path; it cannot be drawn on the plain canvas.
- The field steps at a fixed rate in CLOCK seconds (pause stops it, speed
  scales it) and cannot be rewound: a seek shows the water as it is now. One
  `update` per frame.
- Translucent things under the water are hidden (drawn after the capture):
  make them opaque or alpha-tested.
- Hand the model renderer's `sun_shadow_map()` to the water so the sun's
  shadow and glints respect it.
- `set_wave_speed` refuses a speed the step rate cannot hold, with a message
  naming the limits; the demo shows that message as a read-out.

**See also.** AGENT-README.txt, "WATER".

### Set the water's look, rain and an island

**When you want this.** Tune how the water looks (clear, murky, reflective)
and what disturbs it (rain), and put a solid obstacle in it.

**The shape.** `WaterLook` fields: absorption, turbidity, scattering colour,
caustics (`Option<WaterCaustics>`), roughness, refraction, reflectivity, sun
glint, screen-space reflections, sheen; `WaterDetail` adds fine ripples. The
field takes `set_rain(Some(WaveRain { .. }))`, `set_damping`,
`set_wave_speed`, and `set_mask(Some(&WaveMask))` (per cell 0 water, 1 solid,
between: shallows).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        look.caustics = (s.get("caustics") > 0.0).then(|| WaterCaustics { strength: s.get("caustics"), scale: s.get("caustics-scale"), speed: LOOK_CAUSTICS_SPEED, ..WaterCaustics::default() });
        look.roughness = s.get("roughness");
        look.refraction = s.get("refraction");
        look.reflectivity = s.get("reflectivity");
        look.sun_glint = LOOK_SUN_GLINT;
        look.screen_reflections = s.on("ssr");
        look.sheen = WaterSheen { strength: s.get("sheen"), scale: LOOK_SHEEN_SCALE, height_gain: LOOK_SHEEN_HEIGHT_GAIN, ..WaterSheen::default() };
```

Every effect off shows the floor exactly as it is (useful for checking what
lies under the water):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        if !s.on("effects") {
            look = WaterLook { absorption: Vec3::ZERO, turbidity: 0.0, refraction: 0.0, reflectivity: 0.0, sun_glint: 0.0, caustics: None, screen_reflections: false, local_light_highlights: false, soft_shore: 0.0, sheen: WaterSheen { strength: 0.0, ..WaterSheen::default() }, ..look };
            detail.strength = 0.0;
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        if let Some(field) = self.field.as_mut() {
            let rate = settings.get("rain");
            field.set_rain((rate > 0.0).then_some(WaveRain { rate, radius: LOOK_RAIN_RADIUS, depth: LOOK_RAIN_DEPTH, area: None, seed: 1 }));
            self.speed_message = match field.set_wave_speed(settings.get("wave-speed")) {
                Ok(()) => "accepted".to_string(),
                Err(error) => error.to_string(),
            };
            field.set_damping(settings.get("damping")).map_err(|e| e.to_string())?;
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        if on {
            let (cx, cz, radius) = ISLAND;
            let mask = WaveMask::from_fn(FIELD_GRID.0, FIELD_GRID.1, |u, v| {
                let (x, z) = (u * POOL_SIZE.x - POOL_SIZE.x * 0.5, v * POOL_SIZE.y - POOL_SIZE.y * 0.5);
                let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt();
                // Solid inside the rock; a ramp of a few cells makes its edge a beach.
                ((radius + 0.08 - d) / 0.16).clamp(0.0, 1.0)
            });
            field.set_mask(Some(&mask)).map_err(|e| e.to_string())?;
        } else {
            field.set_mask(None).map_err(|e| e.to_string())?;
        }
```

**Watch for.** The mask only stops the waves; draw something solid there too
(the sample places a rock model sized to the masked disc).

### Stir water with the pointer while drags elsewhere still orbit

**When you want this.** Dragging across the water makes rings; dragging
anywhere else turns the camera.

**The shape.** Decide at the press: map the press's ray onto the still water
with `surface.field_point(&ray)`; if it lands on the water, this press and its
moves and release go to `field.stir(input, &WaveStir, &to_field)` and the
demo's `input` returns true (so the orbit controller does not get them);
otherwise everything goes to the controller.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
    fn input(&mut self, input: &CanvasInput, camera: &Camera, css: (f32, f32)) -> bool {
        if self.settings.get("drag") >= 0.5 {
            return false;
        }
        let (Some(field), surface) = (self.field.as_mut(), &self.surface) else { return false };
        let to_field = |x: f64, y: f64| surface.field_point(&camera.canvas_to_ray(x as f32, y as f32, css.0, css.1));
        let used = match input {
            CanvasInput::PointerDown { x, y, button: PointerButton::Primary, .. } => {
                self.stirring = to_field(*x, *y).is_some();
                self.stirring
            }
            CanvasInput::PointerMove { .. } => self.stirring,
            CanvasInput::PointerUp { .. } => std::mem::take(&mut self.stirring),
            _ => false,
        };
        if used {
            field.stir(input, &STIR, &to_field);
        }
        used
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
/// The pointer's stirring: twice the library's default drop and wake, so a drag rocks the water
/// hard.
const STIR: WaveStir = WaveStir { drop: WaveDrop { position: Vec2::ZERO, radius: 0.14, depth: 0.08 }, wake: WaveWake { position: Vec2::ZERO, radius: 0.15, strength: 0.16, bob: 0.0, bob_rate: 1.2 } };
```

**Watch for.** `stir` does not say whether it used an event; the press-time
decision above is what keeps stirring and orbiting apart.

### Draw open-water waves on a lake from the wind

**When you want this.** A lake or sea whose swell is an exact function of
time - so pausing freezes it and seeking shows the right waves at once - with
islands, shallows and caustics.

**The shape.** `OpenWaterWaves::from_wind(direction, wind_speed, waves,
seed)` makes a seeded wind sea; give it to a `WaterSurface` as `open_waves`
and rebuild it only when its settings change (the same arguments give the same
sea). The lake bed is ordinary geometry under the water (depth tint and
caustics come from the real depth).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        // The sea: rebuilt when its settings change (the same arguments give the same sea).
        let key = (settings.get("wind"), settings.get("direction"), settings.get("waves"), settings.get("seed"));
        if key != self.sea_key {
            self.sea_key = key;
            let sea = OpenWaterWaves::from_wind(key.1.to_radians(), key.0, key.2 as u32, key.3 as u32);
            self.lake.open_waves = Some(sea.clone());
            self.wake.open_waves = Some(sea);
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        self.lake = WaterSurface { center: Vec3::ZERO, size: Vec2::splat(LAKE_SIZE), grid: LAKE_GRID, ..WaterSurface::default() };
```

Local lights leave highlights on the water as on the models:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        if settings.on("lamps") {
            for lamp in &self.lamps {
                lighting.local_lights.push(PointLight::new(*lamp, Color4::new(1.0, 0.72, 0.4, 1.0), 9.0, 16.0).into());
            }
        }
```

**Watch for.** Open-water waves pass through islands and walls, and with few
waves they repeat; `max_height()` gives the highest crest for a read-out.

### Float an object on the waves

**When you want this.** A barrel, boat or swimmer rides the swell, rising
and tilting with it, exact after a pause or seek.

**The shape.** Each frame ask the surface for `height_at(x, z, t)` and
`normal_at(x, z, t)` (the same function of time as the waves), tilt the object
from +Y to the normal, and lower its origin by how much of it sits under the
water line (worked out once from its bounds).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        // The barrel floats with 45 % of its height under water, the dog with 60 %.
        self.barrel_sink = barrel.bounds_min().y * BARREL_SCALE + (barrel.bounds_max().y - barrel.bounds_min().y) * BARREL_SCALE * 0.45;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        // The barrel: at the surface's height, tilted to its normal, every frame.
        let (bx, bz) = BARREL_AT;
        self.barrel_y = self.lake.height_at(bx, bz, t);
        let normal = self.lake.normal_at(bx, bz, t);
        self.barrel_tilt = normal.angle_between(Vec3::Y).to_degrees();
        // The barrel's water line at the surface: its origin sits `barrel_sink` below it (in the
        // barrel's own frame, so it tilts about the water line).
        self.instances[self.barrel].world = Mat4::from_scale_rotation_translation(Vec3::splat(BARREL_SCALE), Quat::from_rotation_arc(Vec3::Y, normal), Vec3::new(bx, self.barrel_y, bz)) * Mat4::from_translation(Vec3::new(0.0, -self.barrel_sink / BARREL_SCALE, 0.0));
```

**Watch for.** `height_at`/`normal_at` include the open-water waves only; a
wave field's heights stay on the GPU.

### Leave a wake behind a swimmer on top of open-water waves

**When you want this.** Something moving through a wavy lake leaves a trail
of ripples - rings from a simulation on top of the swell.

**The shape.** A small `WaveField` with absorbing edges lies under a second,
small `WaterSurface` drawn after the lake in pass B, over the same capture.
Its grid sits on the lake's grid lines with the same cell size, its
`WaterField` has `displace: false` (the field only shades normals), and it is
a few millimetres higher, so the two surfaces meet without a seam. Each frame
the swimmer's position, mapped with `to_field`, sets wake slot 0.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        // The water: the lake, and the wake field's surface over the same capture.
        let cell = LAKE_SIZE / LAKE_GRID as f32;
        let wake_size = WAKE_CELLS as f32 * cell;
        let field = graphics.create_wave_field(&WaveFieldOptions { columns: 128, rows: 128, size: Vec2::splat(wake_size), wave_speed: 2.5, damping: 0.5, edge: WaveEdge::ABSORB, label: Some("wake".to_string()), ..WaveFieldOptions::default() }).map_err(e)?;
        self.lake = WaterSurface { center: Vec3::ZERO, size: Vec2::splat(LAKE_SIZE), grid: LAKE_GRID, ..WaterSurface::default() };
        // The wake surface's vertices are the lake's own (the same cell, on the lake's grid lines),
        // the field only shades its normals, and it lies 3 mm higher: it covers the lake exactly.
        self.wake = WaterSurface { center: Vec3::new(WAKE_CENTER.0, 0.003, WAKE_CENTER.1), size: Vec2::splat(wake_size), grid: WAKE_CELLS, field: Some(WaterField { displace: false, ..WaterField::of(&field) }), ..WaterSurface::default() };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        if let Some(field) = self.field.as_mut() {
            let wake = wake_on.then(|| WaveWake { position: self.wake.to_field(at), radius: 0.35, strength: 0.06, bob: 0.01, ..WaveWake::default() });
            field.set_wake(0, wake).map_err(|e| e.to_string())?;
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        let mut pass = frame.begin_render_pass_with_options(Some(&hdr.view()), None, None, options)?;
        let water_frame = WaterFrame { camera: context.camera, lighting: Some(&self.lighting), time: context.time, sun_shadow: sun.as_ref() };
        water.draw(&mut pass, &water_frame, &self.lake)?;
        if self.settings.get("wake") >= 0.5 {
            water.draw(&mut pass, &water_frame, &self.wake)?;
        }
        models.end_blended(&mut pass)
```

**Watch for.** A wake presses the path travelled since the last update, so it
drags the same trough at any frame rate. Several surfaces share one capture
and do not see each other.

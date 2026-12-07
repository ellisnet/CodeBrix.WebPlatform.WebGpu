# CodeBrix.WebPlatform.WebGpu Blueprints: Scenes and models

These recipes cover the graphics library (the `codebrix-webgpu-graphics`
crate) as the graphics frontend of the GraphicsDemo sample uses it to draw 3D
scenes: sharing the canvas host's device with the library, lit built-in shapes
through the MeshRenderer and its materials, many copies of one mesh in one
instanced draw, a mesh built from your own vertices, a depth buffer of the
layer's own, and a 3D scene drawn straight into the canvas over a 2D layer or
on a frameless, transparent canvas over the page's own content. The camera
recipes drive the OrbitController with mouse, wheel and touch, switch between
perspective and orthographic, frame a model's bounds, move the camera on the
clock instead, and draw an overview inset from a second camera.

The model recipes build GPU models from glTF files in two loads that share
each texture once, place instances from a scene description the backend
sends, choose and normalise models by their bounds, stretch a model to a size,
dissolve between levels of detail and check what frustum culling skipped.
Animated models play their clips on the clock and land on the right pose after
a seek, let the visitor pick a clip, walk actors along paths that are a
function of time and read a node's world position or morph weights. Then
picking with a ray, page text that follows 3D objects, a shell that hosts many
feature scenes through a small trait, labelled read-outs, the FrameTimer's CPU
and GPU timings, and - from the animation frontend - a 3D scene rendered into
a texture the animation library reads.

Reach for this file when a page needs real 3D: models, a camera the visitor
moves, animation clips, or something to click on. Lighting, HDR, particles and
water are in the companion file.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Share the canvas host's device with the graphics library](#share-the-canvas-hosts-device-with-the-graphics-library)
- [Draw lit built-in shapes with the MeshRenderer and materials](#draw-lit-built-in-shapes-with-the-meshrenderer-and-materials)
- [Draw many copies of one mesh in one instanced draw](#draw-many-copies-of-one-mesh-in-one-instanced-draw)
- [Build a mesh from your own vertices and draw it unlit](#build-a-mesh-from-your-own-vertices-and-draw-it-unlit)
- [Give a 3D layer its own depth buffer, sized on resize](#give-a-3d-layer-its-own-depth-buffer-sized-on-resize)
- [Draw a 3D scene straight into the canvas over a 2D layer below](#draw-a-3d-scene-straight-into-the-canvas-over-a-2d-layer-below)
- [Draw 3D models on a frameless, transparent canvas over the page's own content](#draw-3d-models-on-a-frameless-transparent-canvas-over-the-pages-own-content)
- [Drive a camera with the OrbitController: orbit, pan, zoom, touch and auto-orbit](#drive-a-camera-with-the-orbitcontroller-orbit-pan-zoom-touch-and-auto-orbit)
- [Switch a camera between perspective and orthographic](#switch-a-camera-between-perspective-and-orthographic)
- [Frame an orbit camera on a model's bounds](#frame-an-orbit-camera-on-a-models-bounds)
- [Move the camera on the clock's time instead of the orbit controller](#move-the-camera-on-the-clocks-time-instead-of-the-orbit-controller)
- [Draw an overview inset from a second camera into the corner](#draw-an-overview-inset-from-a-second-camera-into-the-corner)
- [Build models in two loads that share each texture once](#build-models-in-two-loads-that-share-each-texture-once)
- [Build each scene's GPU models from page-wide bytes, one model per name](#build-each-scenes-gpu-models-from-page-wide-bytes-one-model-per-name)
- [Place model instances from a scene description and draw them with the ModelRenderer](#place-model-instances-from-a-scene-description-and-draw-them-with-the-modelrenderer)
- [Choose models by their bounds without decoding their textures](#choose-models-by-their-bounds-without-decoding-their-textures)
- [Normalise models of different sizes and turn each about its own centre](#normalise-models-of-different-sizes-and-turn-each-about-its-own-centre)
- [Stretch a model to a given size with its base on the ground](#stretch-a-model-to-a-given-size-with-its-base-on-the-ground)
- [Draw objects with levels of detail that dissolve instead of popping](#draw-objects-with-levels-of-detail-that-dissolve-instead-of-popping)
- [Turn frustum culling on and off and check what it skipped](#turn-frustum-culling-on-and-off-and-check-what-it-skipped)
- [Play model animation clips on the clock and land on the right pose after a seek](#play-model-animation-clips-on-the-clock-and-land-on-the-right-pose-after-a-seek)
- [Play a skinned or morphing model's clip from the clock's time](#play-a-skinned-or-morphing-models-clip-from-the-clocks-time)
- [Let the visitor pick an animation clip from the model's own list](#let-the-visitor-pick-an-animation-clip-from-the-models-own-list)
- [Move actors along paths that are a function of the scene time](#move-actors-along-paths-that-are-a-function-of-the-scene-time)
- [Read a node's world position or morph weights from a posed instance](#read-a-nodes-world-position-or-morph-weights-from-a-posed-instance)
- [Cast a ray from a canvas point to the ground](#cast-a-ray-from-a-canvas-point-to-the-ground)
- [Pick the model under the pointer with a ray](#pick-the-model-under-the-pointer-with-a-ray)
- [Label 3D objects with page text that follows them](#label-3d-objects-with-page-text-that-follows-them)
- [Host many feature scenes on one shell through a small Demo trait](#host-many-feature-scenes-on-one-shell-through-a-small-demo-trait)
- [Publish read-outs from a layer as labelled values with stable ids](#publish-read-outs-from-a-layer-as-labelled-values-with-stable-ids)
- [Measure CPU and GPU frame timings with the FrameTimer](#measure-cpu-and-gpu-frame-timings-with-the-frametimer)
- [Render a 3D scene of the graphics crate into a texture the animation crate reads](#render-a-3d-scene-of-the-graphics-crate-into-a-texture-the-animation-crate-reads)
- [Show an application texture over the frame with a sprite batch on a layer above](#show-an-application-texture-over-the-frame-with-a-sprite-batch-on-a-layer-above)

## Related blueprints

- [BLUEPRINTS-LightingAndEffects.md](BLUEPRINTS-LightingAndEffects.md) - lighting these scenes: environment light, HDR and tone mapping, lights, shadows, glow, particles and water
- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - how the model files, blobs and scene description get from the backend to the page
- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - the device, canvas host, layers and clock these scenes run on
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - raw wgpu, WGSL, input and sprites underneath the scene recipes
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the animation library that reads the rendered 3D texture
- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - brushstrokes that pick their colours from the rendered 3D texture
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## The graphics library on the canvas

### Share the canvas host's device with the graphics library

**Also seen in.** every scene of this frontend (quad_scene.rs, sprite_scene.rs,
viewer_scene.rs, demos/mod.rs)

**When you want this.** You want the graphics crate's resources, pipelines and
renderers, drawing into the same canvas, device and frame as everything else
on the page.

**The shape.** `GraphicsContext::wrap_gpu_context(&gpu)` wraps the page's
`GpuContext` (from `use_gpu()`); keep it in `use_hook` and clone it into the
layers. In a layer's `render`, `begin_canvas_frame(frame, depth)` turns the
host's frame into a graphics frame, and `begin_render_pass(None, None)` LOADS
what is there (a layer never clears).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad_scene.rs
#[component]
pub fn QuadScene(context: GpuContext) -> Element {
    let graphics = use_hook(|| GraphicsContext::wrap_gpu_context(&context));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad_scene.rs
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(QuadRenderer::new(graphics.clone(), view, errors))));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad.rs
            let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
            // None: LOAD what the host and the layers below drew; a layer never clears.
            match graphics_frame.begin_render_pass(None, None) {
                Ok(mut pass) => {
                    pass.set_pipeline(&gpu.pipeline);
                    pass.set_bind_group(0, &gpu.globals);
                    pass.set_bind_group(1, &gpu.material);
                    pass.set_vertex_buffer(0, &gpu.vertices, BufferRange::default());
                    pass.set_index_buffer(&gpu.indices, wgpu::IndexFormat::Uint16, BufferRange::default());
                    pass.draw_indexed(6, DrawIndexedOptions::default());
                }
                Err(error) => failure = Some(error.to_string()),
            };
```

**Watch for.** Animate from `frame.info.time` (the host's clock), never from a
clock of your own, so that pausing and speed apply to every layer.

**See also.** AGENT-README.txt, "THE CONTEXT" and "FRAMES, AND THE CANVAS: THE
GRAPHICS ARE A LAYER".

### Draw lit built-in shapes with the MeshRenderer and materials

**When you want this.** A simple 3D scene - cubes, boxes, spheres, a ground
plane - lit by one key light and an ambient term, without writing shaders.

**The shape.** `prepare` makes a `MeshRenderer`, meshes from `MeshShapes`
(`plane`, `cube`, `box_shape`, `sphere`) through `create_mesh`, and
`LitMaterial`s from `renderer.create_material(colour, MaterialOptions)`. Each
frame the renderer's `begin(pass, camera, lighting)`, `draw(mesh, material,
world)` per object and `end(pass)` record the scene. `SceneLighting` holds the
light and ambient colours.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
/// Makes the renderer, the meshes, the texture and the materials.
fn create_gpu(graphics: &GraphicsContext) -> Result<Gpu, GraphicsException> {
    let renderer = MeshRenderer::new(graphics)?;
    let ground = graphics.create_mesh(&MeshShapes::plane(24.0, 24.0, None, 1.0), Some("ground"))?;
    let cube = graphics.create_mesh(&MeshShapes::cube(1.4, None), Some("cube"))?;
    let tall_box = graphics.create_mesh(&MeshShapes::box_shape(Vec3::new(0.8, 2.4, 0.8), None), Some("tall box"))?;
    let sphere = graphics.create_mesh(&MeshShapes::sphere(0.8, 40, 20, None), Some("sphere"))?;
    let small_cube = graphics.create_mesh(&MeshShapes::cube(0.35, None), Some("small cube"))?;
    let checker = graphics.create_texture_from_rgba(64, 64, &checker_pixels(64), RgbaTextureOptions { mipmaps: true, srgb: true, label: Some("ground checker".to_string()) })?;
    let repeat = graphics.create_sampler(&SamplerDescription::linear_repeat());
    let ground_material = renderer.create_material(Color4::WHITE, MaterialOptions { base_color_texture: Some(&checker), sampler: Some(&repeat), label: Some("ground"), ..MaterialOptions::default() })?;
    ground_material.set_specular_strength(0.05);
    // The checker repeats 12 times across the ground through the material's texture transform.
    ground_material.set_texture_transform(Affine2::from_scale(Vec2::splat(12.0)));
    let cube_material = renderer.create_material(Color4::new(0.85, 0.3, 0.2, 1.0), MaterialOptions { label: Some("cube"), ..MaterialOptions::default() })?;
    let box_material = renderer.create_material(Color4::new(0.95, 0.75, 0.25, 1.0), MaterialOptions { label: Some("tall box"), ..MaterialOptions::default() })?;
    box_material.set_shininess(8.0);
    let sphere_material = renderer.create_material(Color4::new(0.25, 0.45, 0.9, 1.0), MaterialOptions { label: Some("sphere"), ..MaterialOptions::default() })?;
    sphere_material.set_shininess(64.0);
    sphere_material.set_specular_strength(0.6);
    let glass_material = renderer.create_material(Color4::new(0.7, 0.95, 1.0, 0.45), MaterialOptions { label: Some("translucent sphere"), ..MaterialOptions::default() })?;
    let ring_material = renderer.create_material(Color4::new(0.9, 0.9, 0.95, 1.0), MaterialOptions { label: Some("ring"), ..MaterialOptions::default() })?;
    Ok(Gpu { renderer, ground, cube, tall_box, sphere, small_cube, ground_material, cube_material, box_material, sphere_material, glass_material, ring_material, _checker: checker, _repeat: repeat })
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
    /// Draws the scene with the renderer's begin/draw/end.
    fn draw(gpu: &mut Gpu, pass: &mut codebrix_webgpu_graphics::RenderPass<'_>, camera: &Camera, lighting: &SceneLighting, time: f32) -> Result<(), GraphicsException> {
        let renderer = &mut gpu.renderer;
        renderer.begin(pass, camera, Some(lighting))?;
        renderer.draw(&gpu.ground, &gpu.ground_material, Mat4::IDENTITY)?;
        renderer.draw(&gpu.cube, &gpu.cube_material, Mat4::from_rotation_translation(Quat::from_rotation_y(time * 0.6) * Quat::from_rotation_x(0.3), Vec3::new(-1.8, 1.1, 0.4)))?;
        renderer.draw(&gpu.tall_box, &gpu.box_material, Mat4::from_translation(Vec3::new(1.9, 1.2, -1.2)))?;
        renderer.draw(&gpu.sphere, &gpu.sphere_material, Mat4::from_translation(Vec3::new(0.9, 0.8 + 0.25 * (time * 1.3).sin().abs(), 1.6)))?;
        renderer.draw(&gpu.sphere, &gpu.glass_material, Mat4::from_scale_rotation_translation(Vec3::splat(0.9), Quat::IDENTITY, Vec3::new(-0.6, 0.75, -2.2)))?;
        renderer.draw_instanced(&gpu.small_cube, &gpu.ring_material, &ring_worlds(time))?;
        renderer.end(pass)
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        let lighting = SceneLighting { ambient_color: Color4::new(0.22, 0.24, 0.3, 1.0), light_color: Color4::new(1.0, 0.95, 0.86, 1.0), ..SceneLighting::default() };
```

**Watch for.**
- Keep the texture and sampler a material samples alive as long as the
  material (the `_checker` and `_repeat` fields).
- A material whose colour has alpha below 1 is translucent and is drawn after
  the opaque shapes (the pale sphere).
- `last_draw_call_count()` and `last_instance_count()` after `end` make a
  read-out of what the renderer did.

### Draw many copies of one mesh in one instanced draw

**When you want this.** A ring, a crowd, a forest: many copies of one mesh
with one material and different world matrices.

**The shape.** Compute the world matrices for this frame and hand the slice
to `renderer.draw_instanced(mesh, material, &worlds)`. A mirrored copy (a
negative scale) still shades correctly; the renderer splits the run around it
(here the ring becomes three draws).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
/// The world matrices of the ring of small cubes at `time`; the one at index 3 is mirrored.
pub fn ring_worlds(time: f32) -> Vec<Mat4> {
    (0..RING_CUBES)
        .map(|index| {
            let angle = index as f32 * std::f32::consts::TAU / RING_CUBES as f32 + time * 0.25;
            let position = Vec3::new(angle.cos() * 4.2, 0.175 + 0.15 * (time * 2.0 + index as f32).sin().abs(), angle.sin() * 4.2);
            let scale = if index == 3 { Vec3::new(-1.0, 1.0, 1.0) } else { Vec3::ONE };
            Mat4::from_scale_rotation_translation(scale, Quat::from_rotation_y(-angle + time), position)
        })
        .collect()
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        renderer.draw_instanced(&gpu.small_cube, &gpu.ring_material, &ring_worlds(time))?;
```

### Build a mesh from your own vertices and draw it unlit

**When you want this.** Geometry the built-in shapes do not cover - a sloping
pool floor, walls with tiled UVs, a terrain grid - and a surface that shows its
texture's colours exactly, unaffected by light.

**The shape.** Fill `MeshVertex` values (`MeshVertex::white(position, normal,
uv)` or `MeshVertex::new(.., colour)` for vertex colours) and indices, and
call `graphics.create_mesh_from(&vertices, &indices, label)`. A
`LitMaterial`'s `set_unlit(true)` turns lighting off for it.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
    let floor = [
        MeshVertex::white(Vec3::new(-hx, left, -hz), up, Vec2::new(0.0, 0.0)),
        MeshVertex::white(Vec3::new(hx, right, -hz), up, Vec2::new(1.0, 0.0)),
        MeshVertex::white(Vec3::new(hx, right, hz), up, Vec2::new(1.0, 1.0)),
        MeshVertex::white(Vec3::new(-hx, left, hz), up, Vec2::new(0.0, 1.0)),
    ];
    let floor = graphics.create_mesh_from(&floor, &[0, 2, 1, 0, 3, 2], Some("pool floor"))?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        let meshes = graphics.create_mesh_renderer().map_err(e)?;
        let floor_material = meshes.create_material(Color4::WHITE, MaterialOptions { base_color_texture: Some(&texture), sampler: Some(&sampler), label: Some("pool floor"), ..MaterialOptions::default() }).map_err(e)?;
        floor_material.set_unlit(true);
```

A terrain grid with vertex colours by height and normals from the height
function's differences:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
/// The terrain mesh: a grid over the lake, vertex colours by height (silt, sand, grass).
fn terrain(graphics: &GraphicsContext) -> Result<Mesh, GraphicsException> {
    let (n, extent) = (161u32, 260.0f32);
    let cell = extent / (n - 1) as f32;
    let mut vertices = Vec::with_capacity((n * n) as usize);
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (-extent * 0.5 + i as f32 * cell, -extent * 0.5 + j as f32 * cell);
            let y = bed(x, z);
            let (dx, dz) = (bed(x + 0.5, z) - bed(x - 0.5, z), bed(x, z + 0.5) - bed(x, z - 0.5));
            let normal = Vec3::new(-dx, 1.0, -dz).normalize();
            let silt = Vec3::new(0.34, 0.32, 0.26);
            let sand = Vec3::new(0.72, 0.66, 0.48);
            let grass = Vec3::new(0.17, 0.30, 0.11);
            let c = if y < -2.5 { silt.lerp(sand, ((y + 4.5) / 2.0).clamp(0.0, 1.0)) } else { sand.lerp(grass, ((y - 0.3) / 0.6).clamp(0.0, 1.0)) };
            vertices.push(MeshVertex::new(Vec3::new(x, y, z), normal, Vec2::new(i as f32, j as f32), Color4::new(c.x, c.y, c.z, 1.0)));
        }
    }
    let mut indices = Vec::with_capacity(((n - 1) * (n - 1) * 6) as usize);
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            let a = j * n + i;
            indices.extend_from_slice(&[a, a + n, a + 1, a + 1, a + n, a + n + 1]);
        }
    }
    graphics.create_mesh_from(&vertices, &indices, Some("lake bed"))
}
```

The `MeshRenderer` and `ModelRenderer` can share one pass: the meshes first
(`begin`, `draw`, `end`), then the models:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_lake.rs
        meshes.begin(pass, context.camera, Some(&self.lighting))?;
        if let (Some(bed), Some(material)) = (self.bed.as_ref(), self.bed_material.as_ref()) {
            meshes.draw(bed, material, Mat4::IDENTITY)?;
        }
        meshes.end(pass)?;
        models.begin(pass, context.camera, Some(&self.lighting))?;
        for instance in &self.instances {
            models.draw(instance)?;
        }
        models.end_opaque(pass)?;
        context.skybox.draw(pass, context.camera, Some(&self.lighting))
```

### Give a 3D layer its own depth buffer, sized on resize

**When you want this.** A layer draws 3D with depth testing over whatever the
layers below drew, and must not touch their colour.

**The shape.** `resize` makes a depth texture of the surface's size. In
`render`, `begin_canvas_frame(frame, Some(depth))` attaches it, and
`begin_render_pass(None, Some(1.0))` LOADS the colour but CLEARS the layer's
own depth.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
    fn resize(&mut self, _context: &GpuContext, width: u32, height: u32) {
        match self.graphics.create_depth_texture(width, height, DepthTextureOptions { label: Some("lit shapes depth".to_string()), ..DepthTextureOptions::default() }) {
            Ok(depth) => self.depth = Some(depth),
            Err(error) => self.report(error.to_string()),
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        if let (Some(gpu), Some(depth)) = (self.gpu.as_mut(), self.depth.as_ref()) {
            let mut graphics_frame = graphics.begin_canvas_frame(frame, Some(depth));
            // None: LOAD the colour the host and the layers below drew; Some(1.0): clear OUR depth.
            match graphics_frame.begin_render_pass(None, Some(1.0)) {
                Ok(mut pass) => {
                    if let Err(error) = LitShapesRenderer::draw(gpu, &mut pass, &self.camera, &self.lighting, time as f32) {
                        failure = Some(error.to_string());
                    }
                    counts = (gpu.renderer.last_draw_call_count(), gpu.renderer.last_instance_count());
                }
                Err(error) => failure = Some(error.to_string()),
            };
        }
```

**Watch for.** With a depth texture of your own, pass `Some(1.0)` to clear it;
`None` loads depth (which you want only when a lower layer of yours wrote it).
The feature demos use a `CanvasFrameTarget` instead, which keeps the depth at
the canvas's size by itself.

**See also.** "Switch anti-aliasing (4x MSAA) on and off while the page runs"
in BLUEPRINTS-LightingAndEffects.md.

### Draw a 3D scene straight into the canvas over a 2D layer below

**When you want this.** A 3D scene with no sky of its own over a 2D
background layer (a painted backdrop, a UI behind it), without the HDR path's
opaque tone map covering it.

**The shape.** The canvas has two layers: a 2D `Backdrop` layer (a sprite
batch filling bands of colour, identity transform in surface pixels) and the
3D layer above it. The 3D layer draws directly into the canvas (no tone
mapping) and leaves the skybox out, so the backdrop shows wherever the scene
drew nothing - also at 4 samples, because the resolved picture is laid over
the canvas with premultiplied blending.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
    let layers = use_hook(move || {
        let layer = RendererHandle::new(DemoLayer::new(graphics.clone(), kind, bytes, settings, view, timings, errors, CanvasRole::First(shared_camera)));
        if kind.backdrop() {
            CanvasLayers::new(vec![RendererHandle::new(antialiasing::Backdrop::new(graphics.clone())), layer])
        } else {
            CanvasLayers::single(layer)
        }
    });
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/antialiasing.rs
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let (width, height) = (frame.info.width as f32, frame.info.height as f32);
        let Some(sprites) = self.sprites.as_mut() else { return };
        let mut graphics_frame = self.graphics.begin_canvas_frame(frame, None);
        let result: Result<(), GraphicsException> = (|| {
            let mut pass = graphics_frame.begin_render_pass(None, None)?;
            sprites.begin(&pass, SpriteBatchBeginOptions { transform: Affine2::IDENTITY, ..SpriteBatchBeginOptions::default() })?;
            let band = height / BACKDROP_BANDS as f32;
            for i in 0..BACKDROP_BANDS {
                sprites.fill_rectangle(RectangleF::new(0.0, i as f32 * band, width, band.ceil()), Backdrop::band_color(i));
            }
            sprites.fill_circle(Vec2::new(width * 0.78, height * 0.22), height * 0.09, Color4::new(1.0, 0.92, 0.7, 1.0), 64);
            sprites.end(&mut pass)
        })();
        // A failure here only loses the backdrop; the demo layer reports the device's errors.
        let _ = result;
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/antialiasing.rs
        if self.direct {
            // No skybox on the direct path: the layer below shows wherever the scene drew nothing.
            renderer.begin(pass, context.camera, Some(&self.lighting))?;
            for instance in &self.instances {
                renderer.draw(instance)?;
            }
            renderer.end_opaque(pass)?;
            renderer.end_blended(pass)
        } else {
            draw_models(renderer, &self.instances, pass, context, &self.lighting)
        }
```

**Watch for.** On the direct path there is no tone mapping: keep the light
moderate (the demo lowers its key light and sky there), since
`SceneLighting::exposure` is then the scene's only brightness control.

### Draw 3D models on a frameless, transparent canvas over the page's own content

**When you want this.** Models float over a page's own background and text -
a hero illustration, a product turning beside its description - with the page
showing everywhere the models are not, and no fringes at their edges.

**The shape.** The canvas sits `absolute inset-0` inside a `relative` element
that carries the page's background and HTML, with `transparent: true` and no
ring, border or rounded corners. The layer uses the HDR path with the target
cleared to `Color4::TRANSPARENT`, no skybox, and the tone mapper's
`preserve_alpha` on. The host draws the layers into a texture of its own and
writes it onto the surface in the form the browser composites.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
        let mut tone_mapper = self.graphics.create_tone_mapper().map_err(|e| e.to_string())?;
        tone_mapper.operator = ToneMapOperator::KhronosPbrNeutral;
        // DRAWING ON THE PAGE WITH HDR: keep the scene's alpha through the tone map.
        tone_mapper.preserve_alpha = true;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
                let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
                {
                    // The scene into the HDR target, cleared to TRANSPARENT: no sky, no backdrop.
                    let mut pass = graphics_frame.begin_render_pass_to(&hdr.view(), Some(Color4::TRANSPARENT), Some(1.0))?;
                    gpu.renderer.begin(&pass, camera, Some(&lighting))?;
                    for (instance, _, _, _) in &gpu.instances {
                        gpu.renderer.draw(instance)?;
                    }
                    gpu.renderer.end(&mut pass)?;
                }
                // The tone map over the canvas frame (LOAD), keeping the scene's alpha.
                let mut pass = graphics_frame.begin_render_pass(None, None)?;
                gpu.tone_mapper.apply_in_pass(&mut pass, hdr.color())?;
                Ok(())
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
        div { id: "page-surface", class: if dusk() { "relative aspect-video w-full overflow-hidden bg-linear-to-br from-indigo-950 via-purple-800 to-teal-700" } else { "relative aspect-video w-full overflow-hidden bg-linear-to-br from-sky-300 via-rose-200 to-amber-200" },
            div { class: "absolute inset-0 grid grid-cols-6 grid-rows-4",
                for i in 0..24 {
                    div { key: "{i}", class: if (i / 6 + i) % 2 == 0 { "bg-white/25" } else { "" } }
                }
            }
            div { class: "absolute inset-x-10 top-8 text-slate-800",
                h2 { class: "text-3xl font-bold", "Models on the page" }
                p { class: "mt-2 max-w-xl text-base", "This background and this text are the page's own HTML and CSS. The canvas above them has no frame and a transparent background: the models are drawn with HDR on, and everywhere else the page shows through." }
            }
            p { class: "absolute bottom-6 right-10 text-sm text-slate-700", "Ordinary page text, under the canvas." }
            WebGpuCanvas {
                context: context.clone(),
                layers,
                clock: clock.clone(),
                transparent: true,
                id: "page-canvas",
                label: "A few of the viewer's models turning, drawn on a transparent canvas over the page.",
                class: canvas_class,
            }
        }
```

The canvas is hidden with a class, never an inline style (a strict
Content-Security-Policy refuses inline styles):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
    let canvas_class = if hidden() { "invisible absolute inset-0 block h-full w-full touch-none select-none" } else { "absolute inset-0 block h-full w-full touch-none select-none" };
```

**Watch for.**
- Leave `clear_color` unset on a transparent canvas (or give it alpha 0).
- Without `preserve_alpha` the tone map replaces the target and tone-maps
  premultiplied colour as if straight, giving bright or dark rims.
- Without HDR: draw the models straight into the frame (the host's clear is
  transparent) and leave the skybox out.
- A canvas that is purely decorative and must let clicks through can also set
  `interactive: false` (the host then adds `pointer-events: none`); this
  scene keeps the canvas interactive.

**See also.** AGENT-README.txt, "DRAWING ON THE PAGE" (canvas host) and
"DRAWING ON THE PAGE WITH THE GRAPHICS CRATE".

## Cameras

### Drive a camera with the OrbitController: orbit, pan, zoom, touch and auto-orbit

**Also seen in.** viewer.rs, model_layer.rs, more_layer.rs, demos/kit.rs

**When you want this.** The visitor turns a 3D scene with the mouse or
fingers: left drag orbits, right/middle or Shift drag pans, the wheel zooms,
one finger orbits, two fingers pan and pinch. Until the first drag the camera
turns by itself.

**The shape.** An `OrbitCamera` (target, distance, pitch) is wrapped in an
`OrbitController`. The layer forwards every `CanvasInput` to
`controller.input`; each frame it calls `update(time)` (the auto-orbit runs on
the clock's time), `set_viewport(&camera, css_height)` so a pan moves the scene
exactly with the pointer, and `apply(&mut camera)`. A page signal counter asks
for the auto-orbit to start again.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        let mut orbit = OrbitCamera::new();
        orbit.target = Vec3::new(0.0, 0.6, 0.0);
        orbit.set_distance(9.0);
        orbit.set_pitch(0.45);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        let resumes = *self.resume_requests.peek();
        if resumes != self.resumes_seen {
            self.resumes_seen = resumes;
            self.controller.set_auto_orbit(true);
        }
        self.controller.update(time);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        // The canvas's CSS height: a pan moves the scene exactly with the pointer.
        self.controller.set_viewport(&self.camera, frame.info.height as f32 / frame.info.surface_ratio() as f32);
        self.controller.apply(&mut self.camera);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
    /// Drag (or one finger): orbit, the scene following the pointer. Right-button, middle-button or
    /// Shift drag: pan. Wheel: zoom. Two fingers: pan and pinch-zoom.
    fn input(&mut self, input: &CanvasInput) {
        self.controller.input(input);
    }
```

The page's button only bumps a counter the layer reads:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_scene.rs
            button { id: "lit-auto-orbit", class: "{button}", onclick: move |_| resume_requests.set(resume_requests() + 1), "Orbit by itself again" }
```

**Watch for.**
- Call `set_viewport` once per frame with the canvas's CSS height, or pans
  will not follow the pointer exactly.
- The canvas host suppresses the context menu and middle-button autoscroll by
  default, so right and middle drags reach the controller.
- `controller.orbit` exposes yaw, `pitch()`, `distance()`;
  `is_auto_orbiting()` and `pressed_pointer_count()` are handy read-outs.

### Switch a camera between perspective and orthographic

**When you want this.** A technical or map-like view, switchable at run time,
with the wheel still zooming.

**The shape.** Each frame sets `camera.projection` from a page signal. On the
frame the switch to orthographic happens, the orthographic view height is set
once from the orbit distance; from then on the controller zooms the
orthographic view itself.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_shapes.rs
        let orthographic = *self.orthographic.peek();
        self.camera.projection = if orthographic { ProjectionKind::Orthographic } else { ProjectionKind::Perspective };
        if orthographic && !self.was_orthographic {
            // Switched to orthographic: a view height of 0.9 x the distance, set ONCE before the
            // next apply. The controller takes that ratio from the camera and from then on zooms
            // the orthographic view itself (the wheel and a pinch scale the height with the
            // distance, within the distance limits).
            self.camera.orthographic_height = self.controller.orbit.distance() * 0.9;
        }
        self.was_orthographic = orthographic;
```

### Frame an orbit camera on a model's bounds

**When you want this.** A model of unknown size should fill the view, with
zoom limits, pan bounds and near/far planes that suit it.

**The shape.** `OrbitController::frame_box(min, max, &camera, aspect)` puts
the target at the box's centre, picks a distance that fits it, and scales the
distance limits and pan bounds to it. The near and far planes are set from
the model's radius.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
        // Frame the model (OrbitController::frame_box: the target at the box's centre, a distance
        // that fits it in view, distance limits and pan bounds scaled to it); it turns slowly by
        // itself until the first drag.
        let radius = ((model.bounds_max() - model.bounds_min()).length() * 0.5).max(0.01);
        let mut orbit = OrbitCamera::new();
        orbit.set_pitch(0.25);
        let mut controller = OrbitController::new(orbit);
        controller.frame_box(model.bounds_min(), model.bounds_max(), &self.camera, 16.0 / 9.0);
        controller.auto_orbit_start_yaw = 0.6;
        controller.auto_orbit_speed = 0.25;
        self.controller = controller;
        self.camera.near_plane = radius * 0.05;
        self.camera.far_plane = radius * 60.0;
```

### Move the camera on the clock's time instead of the orbit controller

**When you want this.** A fly-through or a fixed vantage point for a test:
the camera follows a path on the scene's clock (so pausing and seeking move
it exactly), switchable with free orbiting.

**The shape.** The shell calls the demo's `place_camera(time, settings,
camera)` after the orbit controller applied; returning early leaves the
controller's camera (free mode). The path is a pure function of the time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
/// The distance along the fly path at `time`: out from FLY_NEAR to FLY_FAR and back, evenly on a
/// logarithmic scale (so a band takes about as long to cross near as far).
fn fly_distance(time: f64) -> f32 {
    let phase = (time / FLY_PERIOD).rem_euclid(1.0) as f32;
    let s = if phase < 0.5 { phase * 2.0 } else { 2.0 - phase * 2.0 };
    FLY_NEAR * (FLY_FAR / FLY_NEAR).powf(s)
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
    fn place_camera(&mut self, time: f64, settings: &Settings, camera: &mut Camera) {
        let mode = settings.get("camera");
        self.fly_distance = fly_distance(time);
        if mode >= 1.5 {
            return;
        }
        let distance = if mode >= 0.5 { settings.get("distance") } else { self.fly_distance };
        let position = self.groves.get(self.marked).map_or(Vec3::ZERO, |g| g.position());
        let direction = Vec3::new(ELEVATION.cos() * HEADING.sin(), ELEVATION.sin(), ELEVATION.cos() * HEADING.cos());
        camera.position = position + direction * distance;
        camera.target = position + Vec3::new(0.0, 3.0, 0.0);
        camera.up = Vec3::Y;
    }
```

### Draw an overview inset from a second camera into the corner

**When you want this.** A minimap or overview: the same scene from another
camera, small, in a corner of the canvas.

**The shape.** In `before_tone_map`, a second renderer (culling off) draws the
scene from an orthographic top-down camera into an HDR target of the inset's
size; a second tone mapper's `apply(frame, source, destination)` maps it into
an 8-bit target of the same size. In `in_tone_map` (the canvas pass, after the
main tone map) a sprite batch draws that target into the corner with a frame.
The overview tints instances temporarily per draw (the tint is read at draw
time) and restores them.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/culling.rs
        let options = HeadlessTargetOptions { format: wgpu::TextureFormat::Rgba16Float, with_depth: true, depth_format: wgpu::TextureFormat::Depth24Plus };
        self.inset = Some(kit.graphics.create_headless_target(INSET.0, INSET.1, options).map_err(|e| e.to_string())?);
        // The inset is tone mapped into an 8-bit picture of its own size (the tone mapper fills a
        // whole target of its source's size), which a sprite batch then puts in the corner.
        let ldr = HeadlessTargetOptions { format: wgpu::TextureFormat::Rgba8UnormSrgb, with_depth: false, depth_format: wgpu::TextureFormat::Depth24Plus };
        self.inset_ldr = Some(kit.graphics.create_headless_target(INSET.0, INSET.1, ldr).map_err(|e| e.to_string())?);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/culling.rs
        let mut camera = Camera::new();
        camera.projection = ProjectionKind::Orthographic;
        camera.position = Vec3::new(0.0, 150.0, 0.0);
        camera.target = Vec3::ZERO;
        camera.up = Vec3::NEG_Z;
        camera.orthographic_height = 70.0;
        camera.near_plane = 1.0;
        camera.far_plane = 400.0;
        let mut pass = frame.begin_render_pass_to(&inset.view(), Some(Color4::new(0.02, 0.03, 0.05, 1.0)), Some(1.0))?;
        renderer.begin(&pass, &camera, Some(&self.lighting))?;
        // Every instance but the ground: those the main view skipped tinted red, the others made
        // light (the tint is taken at draw, so the main view's own draws are not affected).
        for (index, instance) in self.instances.iter_mut().enumerate().skip(1) {
            let skipped = self.outside.get(index).copied().unwrap_or(false) && !instance.never_cull;
            let tint = instance.tint;
            instance.tint = if skipped { Vec3::new(1.0, 0.12, 0.1) } else { Vec3::new(1.6, 1.6, 1.6) };
            let result = renderer.draw(instance);
            instance.tint = tint;
            result?;
        }
        renderer.end(&mut pass)?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/culling.rs
        drop(pass);
        match (self.inset_tone_mapper.as_mut(), self.inset_ldr.as_ref()) {
            (Some(tone_mapper), Some(ldr)) => tone_mapper.apply(frame, inset.color(), &ldr.view()),
            _ => Ok(()),
        }
    }

    fn in_tone_map(&mut self, pass: &mut RenderPass<'_>, _tone_mapper: &mut ToneMapper, size: (u32, u32), _settings: &Settings) -> Result<(), GraphicsException> {
        let (Some(ldr), Some(sprites)) = (self.inset_ldr.as_ref(), self.sprites.as_mut()) else { return Ok(()) };
        if !self.overview {
            return Ok(());
        }
        // The inset in the bottom-right corner, a third of the canvas wide, with a frame.
        let width = size.0 as f32 / 3.0;
        let height = width * INSET.1 as f32 / INSET.0 as f32;
        let place = RectangleF::new(size.0 as f32 - width - 8.0, size.1 as f32 - height - 8.0, width, height);
        sprites.begin(pass, SpriteBatchBeginOptions::default())?;
        sprites.draw(ldr.color(), place, Color4::WHITE);
        sprites.draw_rectangle(place, Color4::new(0.8, 0.85, 1.0, 1.0), 2.0);
        sprites.end(pass)
    }
```

**Watch for.** The AGENT-README also describes a lighter way to draw an
inset: set a viewport on the canvas pass and `apply_in_pass` the inset's HDR
target into it.

## Models

### Build models in two loads that share each texture once

**When you want this.** A scene loads its models in stages (actors first,
props later; a level, then its extras) and many models name the same texture.
Each texture should be decoded and uploaded once for the whole scene.

**The shape.** Keep ONE `GltfModelSet` for the scene. Each stage adds its
models and calls `set.create_models`, which makes GPU models for what was
added since the last call and reuses the GPU textures earlier calls uploaded.
The sample proves the sharing by comparing two models' first textures with
`Rc::ptr_eq`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        let mut set = GltfModelSet::new();
        let mut made: Vec<(usize, Model)> = Vec::new();
        for batch in [&first, &second] {
            model_files::add_models(&mut set, &self.loaded.files, batch, &GltfLoadOptions::default())?;
            let gpu = set.create_models(&self.graphics, &ModelLoadOptions::default()).map_err(|e| e.to_string())?;
            for (k, model) in batch.iter().zip(gpu) {
                made.push((with_file[*k], model));
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
            Some((a, ma, b, mb)) => match (ma.textures().first(), mb.textures().first()) {
                (Some(ta), Some(tb)) if Rc::ptr_eq(ta, tb) => format!("ok: '{}' (first load) and '{}' (second load) hold the same texture of {}", self.scene.models[a].name, self.scene.models[b].name, pack_of(a)),
```

**Watch for.** `GltfLoadOptions::max_texture_size` is the main lever on GPU
memory (decoded textures are uncompressed RGBA8). A shared image is decoded at
the size of the first add that brings it.

### Build each scene's GPU models from page-wide bytes, one model per name

**When you want this.** Several scenes use models from the same files. The
bytes are fetched once for the page; each scene makes its own GPU models from
them (a scene's GPU objects die with its canvas), sharing textures within the
scene, and a scene that edits a model's materials gets a private copy.

**The shape.** A `Kit` wraps the page-wide `KitBytes` and one `GltfModelSet`.
`model(name)` builds a model the first time and returns clones afterwards (a
`Model` is a shared handle); `changed(name, edit)` builds a separate copy and
runs `edit` on it while it is the only handle; `ground()` loads the blob.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/kit.rs
    /// The model `name` (one GPU model per name, shared by every instance of it).
    pub fn model(&mut self, name: &str) -> Result<Model, String> {
        if let Some(model) = self.made.get(name) {
            return Ok(model.clone());
        }
        let model = self.build(name)?;
        self.made.insert(name.to_string(), model.clone());
        Ok(model)
    }

    /// A SEPARATE copy of the model `name`, changed by `edit` while it is the only handle (its
    /// materials: glass, an emissive copy).
    pub fn changed(&mut self, name: &str, edit: impl FnOnce(&mut Model) -> Result<(), GraphicsException>) -> Result<Model, String> {
        let mut model = self.build(name)?;
        edit(&mut model).map_err(|e| format!("The copy of '{name}' could not be changed: {e}"))?;
        Ok(model)
    }
```

**Watch for.** Material edits go through a model that has only one handle;
make the copy, edit it, and only then make instances of it.

### Place model instances from a scene description and draw them with the ModelRenderer

**When you want this.** A scene of many placed models - props, actors - drawn
with physically based shading, the placements coming from data (here the
backend's scene JSON through generated models).

**The shape.** Each placement becomes a `ModelInstance` via
`model.create_instance_at(world)`; the instances are kept in a `Vec`. A
`ModelRenderer` from `create_model_renderer()` draws them: `begin(pass,
camera, lighting)`, `draw(instance)` for each, then `end` (or `end_opaque` and
`end_blended` around a skybox).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        for placement in &self.scene.placements {
            let Some(model) = models.get(placement.model_index as usize) else {
                return Err(format!("The placement of '{}' names model {} of the scene, which has {}.", placement.model, placement.model_index, models.len()));
            };
            // The order: scale, then the turn about Y, then the translation.
            let world = Mat4::from_scale_rotation_translation(Vec3::splat(placement.scale), Quat::from_rotation_y(placement.rotation_y), vec3(&placement.translation));
            triangles += model.triangle_count() as u64;
            instances.push(model.create_instance_at(world));
        }
```

The camera's numbers come from the same description:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        let mut orbit = OrbitCamera::new();
        orbit.target = vec3(&scene.camera.target);
        orbit.set_distance(scene.camera.distance);
        orbit.set_pitch(scene.camera.pitch);
        let mut controller = OrbitController::new(orbit);
        controller.auto_orbit_start_yaw = scene.camera.yaw_start;
        controller.auto_orbit_speed = scene.camera.yaw_per_second;
        let mut camera = Camera::new();
        camera.field_of_view = scene.camera.field_of_view_degrees.to_radians();
        camera.near_plane = scene.camera.near_plane;
        camera.far_plane = scene.camera.far_plane;
```

**Watch for.** `last_draw_call_count()`, `last_instance_count()` and
`pipeline_count()` after the end calls make useful read-outs; validate every
index from data before indexing, and return a message that names the bad
entry.

### Choose models by their bounds without decoding their textures

**When you want this.** You need to look at a model's shape (its size, whether
it stands up) before deciding to load it fully.

**The shape.** Add the model to a throwaway `GltfModelSet` with
`GltfLoadOptions { load_textures: false, .. }` and read its bounds from
`probe.data_set()`; nothing is decoded or uploaded. Then build only the chosen
models into the real set.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
        let shape_only = GltfLoadOptions { load_textures: false, ..GltfLoadOptions::default() };
        let mut standing = Vec::new();
        for index in 0..self.files.models.len() {
            if standing.len() >= MODEL_COUNT {
                break;
            }
            let mut probe = GltfModelSet::new();
            let added = model_files::add_models(&mut probe, &self.files, &[index], &shape_only)?;
            let (min, max) = probe.data_set().models[added[0]].bounds();
            let size = max - min;
            let wide = size.x.max(size.z);
            if size.y > 0.4 * wide && wide > 0.0 {
                standing.push(index);
            }
        }
```

### Normalise models of different sizes and turn each about its own centre

**When you want this.** A row of unrelated models should appear the same size
and spin in place.

**The shape.** Keep, per instance, `1 / radius` (from the bounds), the bounds
centre and a place in the row. Each frame the world matrix is: move to the
place, turn, scale, and first move the model's centre to the origin.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
        for (i, model) in chosen.iter().enumerate() {
            let radius = ((model.bounds_max() - model.bounds_min()).length() * 0.5).max(0.001);
            let place = (i as f32 - (chosen.len() as f32 - 1.0) / 2.0) * 2.4;
            instances.push((model.create_instance(), 1.0 / radius, model.bounds_center(), place));
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
            // Each model turns about its own upright axis, at its place in the row (time from the
            // frame: pausing the clock stops them).
            for (k, (instance, scale, center, place)) in gpu.instances.iter_mut().enumerate() {
                let turn = Quat::from_rotation_y(time * 0.8 + k as f32 * 0.9);
                instance.world = Mat4::from_translation(Vec3::new(*place, 0.0, 0.0)) * Mat4::from_quat(turn) * Mat4::from_scale(Vec3::splat(*scale)) * Mat4::from_translation(-*center);
            }
```

A fixed camera needs no controller - set its position, target and lens once:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
        let mut camera = Camera::new();
        camera.position = Vec3::new(0.0, 1.6, 7.5);
        camera.target = Vec3::new(0.0, 0.0, 0.0);
        camera.field_of_view = 40f32.to_radians();
        camera.near_plane = 0.1;
        camera.far_plane = 100.0;
```

### Stretch a model to a given size with its base on the ground

**When you want this.** A stand-in shape (a rock as a tree canopy, a box as a
building) must fill a given footprint and height, whatever the model's own
size and origin.

**The shape.** Scale by size over the model's bounds extent, after moving the
model's bottom centre to the origin.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
/// The world matrix that stretches `model` to `size` (x, y, z) with its base on the ground at `at`.
fn stretched(model: &Model, size: Vec3, at: Vec3) -> Mat4 {
    let (min, max) = (model.bounds_min(), model.bounds_max());
    let extent = (max - min).max(Vec3::splat(1e-3));
    let scale = size / extent;
    let center = (min + max) * 0.5;
    Mat4::from_translation(at) * Mat4::from_scale(scale) * Mat4::from_translation(Vec3::new(-center.x, -min.y, -center.z))
}
```

### Draw objects with levels of detail that dissolve instead of popping

**When you want this.** Large fields of detailed objects: near, the full set
of models; farther, one simple stand-in; far, a rough shape; beyond a cut-off,
nothing - with no visible pop between levels.

**The shape.** Each object is a `LodInstance::new(place, levels)`, where each
`LodLevel` is a set of `ModelInstance`s (`LodLevel::new(set, distance)`) or one
(`LodLevel::single(instance, distance)`) shown out to its distance. Inside the
fade band (`fade_band`, the last part of each level's range) both levels draw,
dissolving through complementary dither patterns; `hysteresis` stops flicker
at a boundary. The renderer draws them with `draw_lod`; `select_lod` chooses
first, so only the shown levels need animating.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
                let levels = vec![
                    LodLevel::new(set, LEVEL_DISTANCES[0]),
                    LodLevel::single(canopy.create_instance_at(stretched(&canopy, Vec3::new(7.5, 6.5, 7.5), Vec3::ZERO)), LEVEL_DISTANCES[1]),
                    LodLevel::single(far.create_instance_at(stretched(&far, Vec3::new(7.0, 3.5, 7.0), Vec3::ZERO)), LEVEL_DISTANCES[2]),
                ];
                self.groves.push(LodInstance::new(place, levels).map_err(|e| e.to_string())?);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
        for lod in self.groves.iter_mut().chain(self.tests.iter_mut()) {
            lod.fade_band = band;
            lod.hysteresis = hysteresis;
        }
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_lod_distance_scale(settings.get("quality"));
            renderer.set_frustum_culling(settings.on("culling"));
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
        if self.shown {
            for (index, lod) in lods.iter_mut().enumerate() {
                if self.isolate && index != marked {
                    continue;
                }
                // Choose first, animate only what is shown, then draw (draw_lod chooses the same).
                if renderer.select_lod(lod)? != LodState::Culled {
                    for level in lod.shown_levels_mut() {
                        AnimationPlayer::update_all_to(&mut level.instances, context.time);
                    }
                }
                renderer.draw_lod(lod)?;
            }
        }
```

The cut-off is the last level's distance; turning it off makes that level
reach forever:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lod.rs
                lod.set_max_distance(2, cut).map_err(|e| e.to_string())?;
```

**Watch for.**
- `set_lod_distance_scale` is the quality knob: it multiplies every level's
  distance.
- Per-level tints (`lod.level_mut(level)`) make the levels visible while
  tuning; set them only when the choice changes, not every frame.
- A dissolving level's shadow dissolves with it.
- `lod.state()` returns `LodState` (`Level`, `Fading { from, to, progress }`,
  `Culled`, `BeyondCutOff`, `NotDrawn`) for read-outs; `frame_stats()` adds
  `fading_lods` and `culled_lods`.

### Turn frustum culling on and off and check what it skipped

**When you want this.** Large scenes where most objects are outside the view
at any time; you want the renderer to skip them, and to be able to see what
it skipped.

**The shape.** `ModelRenderer::set_frustum_culling(bool)` (on by default);
`frame_stats()` reports `culled_instances`, `instances`, `draw_calls`. An
instance marked `never_cull` is always drawn. The page can make the same test
itself: `CullVolume::from_camera(camera, aspect)` against each instance's
`model().culling_bounds()` placed by its world matrix.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/culling.rs
        archer.never_cull = settings.on("never-cull");
        archer.animation().update_to(frame.time);
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_frustum_culling(settings.on("culling"));
        }
        // The page's own test of each instance against the camera's view (the renderer's rule).
        let view = CullVolume::from_camera(frame.camera, aspect(frame.css));
        self.outside = self.instances.iter().map(|i| {
            let (min, max) = i.model().culling_bounds();
            !view.intersects_transformed_box(min, max, i.world)
        }).collect();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/culling.rs
        let stats = self.stats();
        let predicted = self.outside.iter().zip(self.instances.iter()).filter(|(outside, instance)| **outside && !instance.never_cull).count();
        let culling = self.renderer.as_ref().is_some_and(|r| r.frustum_culling());
        out.push(Readout::new("queued", "Instances queued", self.instances.len()));
        out.push(Readout::new("culled", "Culled by the renderer", stats.culled_instances));
        out.push(Readout::new("outside", "Outside the view (the page's own test, never_cull excluded)", predicted));
        out.push(Readout::new("agree", "The two agree", if !culling { "culling is off" } else if predicted == stats.culled_instances { "yes" } else { "NO" }));
```

**Watch for.** Culling must not change the picture, only the counts: turning
it off is the check.

## Animated models

### Play model animation clips on the clock and land on the right pose after a seek

**When you want this.** Animated models (walk cycles, a chest opening,
cross-fading routines) must stop with the clock's pause, scale with its speed,
and - after a seek - show the pose that playing up to that time would show.

**The shape.** Each `ModelInstance` has an `AnimationPlayer`
(`instance.animation()`). Every frame the actors' update compares the time
with the last time plus delta: in ordinary playback it starts due clips
(`play_named`, `cross_fade_named`) and advances every player by `delta`; on a
jump it re-poses every actor from the schedule itself (`stop`, then
`play_named` with a `start_time`, or a cross-fade rebuilt with
`blend_named`, `set_weight` and `fade_to`), then `evaluate()`. The actors'
world matrices are a function of the time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_actors.rs
    pub fn update(&mut self, time: f64, delta: f64, instances: &mut [ModelInstance]) -> Result<(), String> {
        let jumped = match self.last_time {
            None => true,
            Some(last) => (time - last - delta).abs() > 1e-6,
        };
        if jumped {
            if self.last_time.is_some() {
                self.seeks += 1;
            }
            self.pose_at(time, instances)?;
        } else {
            for actor in &mut self.actors {
                if actor.data.routine.is_empty() {
                    continue;
                }
                let step = routine_step(time, actor.data.time_offset, self.routine_seconds);
                if Some(step) != actor.routine_step {
                    let clip = routine_clip(&actor.data.routine, step);
                    let mut player = instances[actor.instance].animation();
                    let started = if actor.routine_step.is_none() { player.play_named(clip, PlayOptions::default()).map(|_| ()) } else { player.cross_fade_named(clip, self.cross_fade_seconds, PlayOptions::default()).map(|_| ()) };
                    started.map_err(|e| format!("{}: {e}", actor.data.model))?;
                    actor.routine_step = Some(step);
                }
            }
            for actor in &self.actors {
                instances[actor.instance].animation().update(delta as f32);
            }
        }
        for actor in &self.actors {
            instances[actor.instance].world = Self::world_at(&actor.data, time as f32);
        }
        self.last_time = Some(time);
        Ok(())
    }
```

Re-posing inside a cross-fade rebuilds both clips at the right weights:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_actors.rs
                if step > first && since < self.cross_fade_seconds {
                    // Inside the cross-fade from the previous step's clip.
                    let previous = routine_clip(&actor.data.routine, step - 1);
                    let fraction = since / self.cross_fade_seconds;
                    let rest = self.cross_fade_seconds - since;
                    let old = player.play_named(previous, PlayOptions { start_time: t - starts(step - 1), ..PlayOptions::default() }).map_err(|e| format!("{name}: {e}"))?;
                    old.set_weight(1.0 - fraction);
                    old.fade_to(0.0, rest, true);
                    let new = player.blend_named(clip, fraction, PlayOptions { start_time: t - starts(step), ..PlayOptions::default() }).map_err(|e| format!("{name}: {e}"))?;
                    new.fade_to(1.0, rest, false);
                } else {
                    player.play_named(clip, PlayOptions { start_time: t - starts(step), ..PlayOptions::default() }).map_err(|e| format!("{name}: {e}"))?;
                }
                actor.routine_step = Some(step);
            }
            player.evaluate();
```

The layer calls the update first in every frame, with the frame's time and
delta:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        // The actors at the frame's time (the host's clock: pause, speed and seeks apply).
        let mut actor_failure = None;
        if let Some(gpu) = self.gpu.as_mut() {
            if let Err(error) = gpu.actors.update(time, delta, &mut gpu.instances) {
                actor_failure = Some(error);
            }
        }
```

**Watch for.**
- The first frame counts as a jump (`last_time` is `None`), so the initial
  pose comes from the same schedule as a seek.
- A looping clip given its own `start_time` offset keeps actors of one model
  out of step.
- `player.state_count()` and `get_state(i)` (name, weight) let the page show a
  cross-fade in progress.

**See also.** AGENT-README.txt, "ANIMATION PLAYBACK, SKINNING AND MORPH
TARGETS".

### Play a skinned or morphing model's clip from the clock's time

**When you want this.** One animated model - a skinned character, a shape
with morph targets - should hold its pose while the clock is paused and jump
to the matching place when the clock is sought, with no jump detection of your
own.

**The shape.** `prepare` makes the model (from glTF files or a blob), an
instance, and starts a clip with `play_named`. Every frame
`player.update_to(frame.info.time)` poses the instance at the clock's time.
The `ModelRenderer` skins it on the GPU from the instance's joint palette or
morphs it from its morph weights; nothing else is needed.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
    /// Makes the GPU model.
    fn create_model(&self, graphics: &GraphicsContext) -> Result<Model, String> {
        match self {
            ModelSource::Blob(bytes) => graphics.load_model(bytes, &ModelLoadOptions::default()).map_err(|e| e.to_string()),
            ModelSource::Files(files) => {
                let mut set = GltfModelSet::new();
                model_files::add_models(&mut set, files, &[0], &GltfLoadOptions::default())?;
                set.create_models(graphics, &ModelLoadOptions::default()).map_err(|e| e.to_string())?.into_iter().next().ok_or_else(|| "The model file gave no model.".to_string())
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
        let model = self.source.create_model(&self.graphics)?;
        let mut instance = model.create_instance();
        let clip = self.clip.peek().clone();
        instance.animation().play_named(&clip, PlayOptions::default()).map_err(|e| e.to_string())?;
        self.playing = clip;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
            {
                let mut player = gpu.instance.animation();
                if wanted != self.playing {
                    // A new clip from the page: cross-fade to it over a third of a second.
                    match player.cross_fade_named(&wanted, 0.3, PlayOptions::default()) {
                        Ok(_) => self.playing = wanted.clone(),
                        Err(error) => failures.push(error.to_string()),
                    }
                }
                // The pose at the frame's time.
                player.update_to(time);
                if let Some(state) = player.get_state(player.state_count().saturating_sub(1)) {
                    view.clip = state.name().unwrap_or("").to_string();
                    view.clip_time = (state.time() * 1000.0).round() / 1000.0;
                }
                view.states = player.state_count();
            }
```

**Watch for.** `update_to(time)` follows the time; `update(delta)` adds up
deltas (the viewer's actors use that, with their own jump handling). Choose
`update_to` unless you need per-actor offsets and schedules.

### Let the visitor pick an animation clip from the model's own list

**When you want this.** A model carries several clips; a select lists them
and switching cross-fades.

**The shape.** The layer publishes the model's clip names
(`model.animations()`) into its view signal; the page shows a `select` when
there is more than one and writes the choice into a `clip` signal; the layer
compares it with what plays and cross-fades (see "Play a skinned or morphing
model's clip from the clock's time").

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
            let model = gpu.instance.model().clone();
            view.clips = model.animations().iter().map(|a| a.name.clone().unwrap_or_else(|| a.index.to_string())).collect();
            view.skins = model.skins().len();
            view.joints = model.skins().iter().map(|s| s.joint_count()).sum();
            view.morph_targets = model.meshes().iter().flat_map(|m| m.primitives.iter()).map(|p| p.morph_targets.len()).sum();
            view.triangles = model.triangle_count();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_scene.rs
            if shown.clips.len() > 1 {
                label { r#for: "{id}-clip-select", class: "text-sm text-slate-300", "Clip" }
                select {
                    id: "{id}-clip-select",
                    class: "{field}",
                    onchange: move |event: Event<FormData>| clip.set(event.value()),
                    for name in shown.clips.iter() {
                        option { value: "{name}", selected: *name == clip(), "{name}" }
                    }
                }
            }
```

### Move actors along paths that are a function of the scene time

**When you want this.** Walkers on a ring, a bird circling and bobbing: their
placement must be exact after a pause or a seek.

**The shape.** A pure function returns the world matrix for an actor at a
time; the motion kind and its numbers come from data. The update sets each
instance's `world` from it every frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_actors.rs
    /// The world matrix of `actor` at scene time `time`.
    pub fn world_at(actor: &SceneActor, time: f32) -> Mat4 {
        let scale = Vec3::splat(actor.scale);
        match actor.motion.as_str() {
            "walk" => {
                let angle = actor.base_angle + time * actor.angular_speed;
                let position = Vec3::new(angle.sin(), 0.0, angle.cos()) * actor.radius;
                Mat4::from_scale_rotation_translation(scale, Quat::from_rotation_y(angle + std::f32::consts::FRAC_PI_2), position)
            }
            "fly" => {
                let angle = time * actor.angular_speed;
                let position = Vec3::new(angle.sin() * actor.radius, actor.height + (time * actor.bob_rate).sin() * actor.bob_amplitude, angle.cos() * actor.radius);
                Mat4::from_scale_rotation_translation(scale, Quat::from_rotation_y(angle - std::f32::consts::FRAC_PI_2), position)
            }
            _ => {
                let t = &actor.translation;
                Mat4::from_scale_rotation_translation(scale, Quat::from_rotation_y(actor.rotation_y), Vec3::new(t.x, t.y, t.z))
            }
        }
    }
```

A fingerprint of every animated node's local transform is a cheap way for a
test to see that a pose changed (or did not):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_actors.rs
    pub fn pose_signature(&self, instances: &[ModelInstance]) -> f64 {
        self.actors
            .iter()
            .flat_map(|a| instances[a.instance].local_transforms().iter())
            .map(|l| (l.translation.x + l.translation.y + l.translation.z + l.rotation.x + l.rotation.y + l.rotation.z + l.rotation.w) as f64)
            .sum()
    }
```

### Read a node's world position or morph weights from a posed instance

**When you want this.** Attach something to a bone (a weapon to a hand), aim
at a joint, or check in a test that an animation really moves.

**The shape.** Find the node once (`model.find_node(name)`, or the first node
with morph weights); after posing, read
`instance.get_node_world_matrix(node)` (its `w_axis` is the position) or
`instance.get_morph_weights(node)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
        let probe_node = match self.probe {
            Probe::Node(name) => model.find_node(name),
            Probe::MorphWeights => model.nodes().iter().position(|n| !n.default_morph_weights.is_empty()),
        };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_layer.rs
            view.probe = match (self.probe, gpu.probe_node) {
                (Probe::Node(name), Some(node)) => {
                    let p: Vec3 = gpu.instance.get_node_world_matrix(node).w_axis.truncate();
                    format!("{name} at ({:.4}, {:.4}, {:.4})", p.x, p.y, p.z)
                }
                (Probe::MorphWeights, Some(node)) => {
                    let weights: Vec<String> = gpu.instance.get_morph_weights(node).iter().map(|w| format!("{w:.4}")).collect();
                    format!("weights {}", weights.join(" "))
                }
                (Probe::Node(name), None) => format!("the model has no node named '{name}'"),
                (Probe::MorphWeights, None) => "the model has no morph weights".to_string(),
            };
```

## Picking and labels

### Cast a ray from a canvas point to the ground

**When you want this.** A click or touch should land on the ground plane - to
place an effect, stir water, aim.

**The shape.** `camera.canvas_to_ray(x, y, css_width, css_height)` gives a ray
for a CSS-pixel point; intersect it with y = 0.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// A point on the ground plane (y = 0) under the canvas point (x, y), if the ray reaches it.
pub fn ground_point(camera: &Camera, x: f32, y: f32, css: (f32, f32)) -> Option<Vec3> {
    let ray = camera.canvas_to_ray(x, y, css.0, css.1);
    if ray.direction.y.abs() < 1e-5 {
        return None;
    }
    let distance = -ray.origin.y / ray.direction.y;
    (distance > 0.0).then(|| ray.at(distance))
}
```

### Pick the model under the pointer with a ray

**When you want this.** Click to select an object in a 3D scene.

**The shape.** `camera.canvas_to_ray(x, y, css_width, css_height)` gives the
ray; `ray.nearest_box_hit(iter of (min, max, world))` returns the index and
distance of the nearest box it enters. The boxes are each instance's
`model().culling_bounds()` (covering every pose of its clips) or its rest-pose
bounds, placed by its world matrix. Only a release that is not `cancelled`
and lands within a few pixels of its press counts as a click. The picked
instance is highlighted with a `tint`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/picking.rs
                if let Some((x0, y0)) = self.pressed_at.take() {
                    if !*cancelled && (x - x0).abs() < 4.0 && (y - y0).abs() < 4.0 {
                        let ray = camera.canvas_to_ray(*x as f32, *y as f32, css.0, css.1);
                        // Every instance but the ground (index 0), by its pose-covering box.
                        let hit = ray.nearest_box_hit(self.instances.iter().skip(1).map(|i| {
                            let (min, max) = self.pick_box(i);
                            (min, max, i.world)
                        }));
                        self.last_click = Some((*x as f32, *y as f32));
                        match hit {
                            Some((k, distance)) => {
                                self.picked = Some((k + 1, distance));
                                self.picks += 1;
                            }
                            None => {
                                self.picked = None;
                                self.misses += 1;
                            }
                        }
                    }
                }
                false
            }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/picking.rs
    /// The box an instance is picked by (model space): the one covering every pose of its clips,
    /// or its rest pose's.
    fn pick_box(&self, instance: &ModelInstance) -> (Vec3, Vec3) {
        let model = instance.model();
        if self.rest_boxes { (model.bounds_min(), model.bounds_max()) } else { model.culling_bounds() }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/picking.rs
        for (index, instance) in self.instances.iter_mut().enumerate() {
            instance.tint = if self.picked.is_some_and(|(p, _)| p == index) { PICKED_TINT } else { Vec3::ONE };
        }
```

**Watch for.** Pose-covering boxes hold every pose of every clip, so they can
be much larger than what is on screen (a bird's take-off and landing); rest
boxes are tighter but miss limbs that move. Only instances with an animation
player get `update_to` (`has_animation_player()`).

### Label 3D objects with page text that follows them

**When you want this.** Names, health bars or prices over 3D objects, in
crisp, accessible HTML rather than GPU text.

**The shape.** Each frame the layer projects a point above each object with
`camera.world_to_canvas(point, css_width, css_height)` (CSS pixels, with an
`in_view` flag) and publishes a list of labels in its view signal. The page
renders them as absolutely positioned spans in a `pointer-events-none` layer
over the canvas, hidden when out of view.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/picking.rs
    fn labels(&self, camera: &Camera, css: (f32, f32)) -> Vec<PageLabel> {
        if !self.labels_on {
            return Vec::new();
        }
        self.instances.iter().enumerate().skip(1).map(|(index, instance)| {
            let (min, max) = self.pick_box(instance);
            let top = instance.world.transform_point3(Vec3::new((min.x + max.x) * 0.5, max.y, (min.z + max.z) * 0.5));
            let at = camera.world_to_canvas(top, css.0, css.1);
            PageLabel { key: format!("{index}"), text: self.names[index].clone(), x: at.x, y: at.y, shown: at.in_view, highlighted: self.picked.is_some_and(|(p, _)| p == index) }
        }).collect()
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
            div { id: "{slug}-label-layer", class: "pointer-events-none absolute inset-0 overflow-hidden",
                for label in shown.labels.iter() {
                    span {
                        key: "{label.key}",
                        id: "{slug}-label-{label.key}",
                        class: if !label.shown { "hidden" } else if label.highlighted { "absolute -translate-x-1/2 -translate-y-full whitespace-nowrap rounded bg-amber-300 px-1.5 py-0.5 text-xs font-semibold text-slate-950" } else { "absolute -translate-x-1/2 -translate-y-full whitespace-nowrap rounded bg-slate-950/75 px-1.5 py-0.5 text-xs text-slate-100 ring-1 ring-white/20" },
                        left: "{label.x:.1}px",
                        top: "{label.y:.1}px",
                        "{label.text}"
                    }
                }
            }
```

**Watch for.** The labels' `left`/`top` are Dioxus style properties set from
Rust each frame; the Tailwind translate classes centre each label over its
point and lift it above.

## Hosting many scenes and measuring them

### Host many feature scenes on one shell through a small Demo trait

**When you want this.** Several 3D scenes share everything but their content:
the HDR target, tone mapper, orbit camera, clock buttons, controls, read-outs,
timings. Write the plumbing once and let each scene supply only what differs.

**The shape.** A `Demo` trait has required methods (`build`, `update`,
`draw`, `stats`, `readouts`) and defaulted hooks for what only some scenes
need (`before_scene` for compute steps, `after_scene` for bloom,
`before_tone_map` and `in_tone_map` for an inset, `water_pass`, `labels`,
`input`, `sample_count`, `direct_to_canvas`, `place_camera`). One `DemoLayer`
(a `CanvasRenderer`) owns the shared parts and calls the hooks in order each
frame. A `DemoKind` enum maps to `Box<dyn Demo>` and to each scene's static
controls and legend.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// A demo scene on the shell: builds its instances, moves them each frame, draws them.
pub trait Demo {
    /// Makes the demo's models, instances and renderers; says how to frame the camera.
    fn build(&mut self, kit: &mut Kit<'_>) -> Result<Framing, String>;
    /// Called when the canvas is resized (in device pixels).
    fn resize(&mut self, _graphics: &GraphicsContext, _width: u32, _height: u32) -> Result<(), String> {
        Ok(())
    }
    /// Moves the scene to the frame's time and reads the settings.
    fn update(&mut self, frame: &DemoFrame<'_>, settings: &Settings) -> Result<(), String>;
    /// Work recorded before the scene pass (compute steps).
    fn before_scene(&mut self, _frame: &mut GraphicsFrame<'_>, _delta: f64, _settings: &Settings) -> Result<(), GraphicsException> {
        Ok(())
    }
    /// Draws the scene into the HDR target's pass (opaque, skybox, blended).
    fn draw(&mut self, pass: &mut RenderPass<'_>, context: &mut DrawContext<'_>) -> Result<(), GraphicsException>;
```

The shell's HDR frame, in the order the hooks run:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
                let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
                gpu.demo.before_scene(&mut graphics_frame, delta, &settings)?;
                {
                    let options = RenderPassOptions { timestamps: gpu.timer.as_mut().and_then(|t| t.pass("scene")), ..RenderPassOptions::default() };
                    let mut pass = graphics_frame.begin_render_pass_with_options(Some(&hdr.view()), Some(Color4::BLACK), Some(1.0), &options)?;
                    let mut context = DrawContext { camera, skybox: &mut gpu.skybox, time };
                    gpu.demo.draw(&mut pass, &mut context)?;
                }
                if gpu.demo.has_water_pass() {
                    let options = RenderPassOptions { timestamps: gpu.timer.as_mut().and_then(|t| t.pass("water")), ..RenderPassOptions::default() };
                    let mut context = DrawContext { camera, skybox: &mut gpu.skybox, time };
                    gpu.demo.water_pass(&mut graphics_frame, hdr, &options, &mut context)?;
                }
                gpu.demo.after_scene(&mut graphics_frame, hdr.color(), &settings)?;
                gpu.demo.before_tone_map(&mut graphics_frame, camera, &settings)?;
                {
                    let options = RenderPassOptions { timestamps: gpu.timer.as_mut().and_then(|t| t.pass("tone map")), ..RenderPassOptions::default() };
                    let mut pass = graphics_frame.begin_render_pass_with_options(None, None, None, &options)?;
                    gpu.tone_mapper.apply_in_pass(&mut pass, hdr.color())?;
                    gpu.demo.in_tone_map(&mut pass, &mut gpu.tone_mapper, size, &settings)?;
                }
```

The usual drawing of a demo, shared as a helper:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// The usual drawing of a set of instances: begin, every instance, the opaque parts, the sky
/// behind them, then the blended parts.
pub fn draw_models(renderer: &mut ModelRenderer, instances: &[ModelInstance], pass: &mut RenderPass<'_>, context: &mut DrawContext<'_>, lighting: &SceneLighting) -> Result<(), GraphicsException> {
    renderer.begin(pass, context.camera, Some(lighting))?;
    for instance in instances {
        renderer.draw(instance)?;
    }
    renderer.end_opaque(pass)?;
    context.skybox.draw(pass, context.camera, Some(lighting))?;
    renderer.end_blended(pass)
}
```

**Watch for.** The shell frames the camera from the `Framing` a demo's
`build` returns (a box, yaw, pitch, a distance scale, auto-orbit), sets near
and far planes from the box's radius, and uses the context's
`default_environment()` (the procedural sky) for every demo.

### Publish read-outs from a layer as labelled values with stable ids

**When you want this.** Every scene reports numbers (counts, states) the page
shows and browser tests read.

**The shape.** A `Readout { key, label, value }` list is filled by the demo's
`readouts` each frame and published in the layer's view signal; the page
renders "label: value" with the value in an element `<slug>-<key>`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// One read-out line of a demo: shown as "label: value", the value in the element `<slug>-<key>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Readout {
    /// The id suffix.
    pub key: &'static str,
    /// What it is.
    pub label: &'static str,
    /// Its value now.
    pub value: String,
}

impl Readout {
    /// A read-out.
    pub fn new(key: &'static str, label: &'static str, value: impl ToString) -> Readout {
        Readout { key, label, value: value.to_string() }
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
            for readout in shown.readouts.iter() {
                p { key: "{readout.key}", class: "text-slate-300",
                    "{readout.label}: " span { id: "{slug}-{readout.key}", class: "font-mono text-white", "{readout.value}" }
                }
            }
```

The layer's error list skips duplicates, so an error repeated every frame is
shown once:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
    fn report(&mut self, error: String) {
        let mut errors = self.errors.write();
        if errors.len() < 20 && !errors.contains(&error) {
            errors.push(error);
        }
    }
```

### Measure CPU and GPU frame timings with the FrameTimer

**When you want this.** A performance read-out under a scene: CPU time of the
frame, GPU time per marked pass (where `timestamp-query` exists), smoothed
values, and the renderer's counts.

**The shape.** `graphics.create_frame_timer(FrameTimerOptions)` once. Each
frame: `timer.begin_frame()`, `timer.pass("name")` into each marked pass's
`RenderPassOptions::timestamps`, `set_count(name, value)` for counts, then
`timer.end_frame(&mut graphics_frame)`. `timer.timings()` returns
`FrameTimings`; the layer publishes it only twice a second, because every
frame changes too fast to read.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
        let timer = match self.graphics.create_frame_timer(FrameTimerOptions { label: Some(format!("{} timer", self.kind.slug())), ..FrameTimerOptions::default() }) {
            Ok(timer) => Some(timer),
            Err(error) => {
                self.report(format!("The frame timer could not be made: {error}"));
                None
            }
        };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
                if let Some(timer) = gpu.timer.as_mut() {
                    let stats = gpu.demo.stats();
                    timer.set_count("draw calls", stats.draw_calls as u64);
                    timer.set_count("instances", stats.instances as u64);
                    timer.set_count("culled", stats.culled_instances as u64);
                    timer.set_count("shadow passes", stats.shadow_passes as u64);
                    timer.end_frame(&mut graphics_frame);
                }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
            // The timings read-out changes too fast to read every frame: twice a second.
            let now = kit::now_ms();
            if now - self.timings_shown_at >= 500.0 {
                if let Some(timer) = gpu.timer.as_ref() {
                    timing_line = Some(TimingsView::from_timings(timer.timings()));
                    self.timings_shown_at = now;
                }
            }
```

The read-out says why there are no GPU numbers where the browser lacks the
feature:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/timings.rs
    pub fn from_timings(timings: &FrameTimings) -> TimingsView {
        let gpu = if !timings.gpu_available {
            "not available (this browser offers no timestamp-query)".to_string()
        } else {
            match (timings.gpu_total_ms, timings.gpu_total_ms_smoothed) {
                (Some(total), Some(smoothed)) => format!("{total:.2} ms (smoothed {smoothed:.2} ms) from frame {}", timings.gpu_frame.unwrap_or(0)),
                _ => "waiting for the first results".to_string(),
            }
        };
```

**Watch for.** GPU times arrive a few frames late, because the browser hands
timestamp results back asynchronously; `FrameTimings::gpu_frame` names the
frame they come from (None until the first results arrive), while the CPU
values are those of the last frame that ended. Passes not marked (shadow
passes, particle steps) are not in the GPU total. `FrameTimings` implements
`Display` for a one-line summary.

## The graphics library inside an animation

### Render a 3D scene of the graphics crate into a texture the animation crate reads

**Also seen in.** `samples/GraphicsDemo/frontends/animation/src/demo/simulated_pond.rs` (the graphics crate's wave field as a water texture)

**When you want this.** A 2D animation that takes its colours (or water) from
a 3D scene - a painted forest that turns with the camera - on the same GPU
device, in the same frame.

**The shape.** A canvas layer below the animation layer wraps the canvas
host's device with `GraphicsContext::wrap_gpu_context` in `prepare`. On the
first frame it is wanted it builds the models (`GltfModelSet::add` with the
fetched files, `create_models`, a blob through `load_model`), the renderers,
an `Rgba16Float` HDR target and an `Rgba8UnormSrgb` target, and publishes the
8-bit target's view as an `ExternalPicture` with `PictureEncoding::Linear`.
Each frame it draws the scene on the HDR path - opaque models, the skybox,
blended parts - and tone-maps into the 8-bit target; it never draws on the
canvas.

**Code.**

Building the 3D source once:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
impl Scene3d {
    fn build(graphics: &GraphicsContext, bytes: &SceneModelBytes) -> Result<Scene3dGpu, String> {
        let error = |e: GraphicsException| e.to_string();
        let mut set = GltfModelSet::new();
        let lookup = |address: &str| bytes.files.get(address).map(|b| b.as_slice());
        for (name, pack, document) in &bytes.models {
            set.add(document, name, Some(pack), &lookup, &GltfLoadOptions::default()).map_err(|e| format!("The model '{name}' could not be built: {e}"))?;
        }
        let made = set.create_models(graphics, &ModelLoadOptions::default()).map_err(error)?;
        let ground = graphics.load_model(&bytes.ground, &ModelLoadOptions::default()).map_err(error)?;
        let place = |index: usize, scale: f32, yaw: f32, at: Vec3| made[index].create_instance_at(Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::from_rotation_y(yaw), at));
        let mut instances = vec![ground.create_instance()];
        for (k, (index, scale, at)) in [(1usize, 2.6f32, Vec3::new(-3.5, 0.0, -2.0)), (2, 2.8, Vec3::new(3.0, 0.0, -3.0)), (1, 2.4, Vec3::new(1.0, 0.0, -6.0)), (2, 2.6, Vec3::new(-5.5, 0.0, 3.0)), (3, 1.8, Vec3::new(2.5, 0.0, 2.5)), (4, 1.9, Vec3::new(-2.0, 0.0, 3.5)), (1, 2.6, Vec3::new(5.5, 0.0, 2.0))].into_iter().enumerate() {
            instances.push(place(index, scale, k as f32 * 1.3, at));
        }
        let mut archer = made[0].create_instance_at(Mat4::from_scale(Vec3::splat(2.0)));
        archer.animation().play_named("walk", PlayOptions::default()).map_err(|e| e.to_string())?;
        let archer_index = instances.len();
        instances.push(archer);
        let hdr = graphics.create_headless_target(SOURCE_SIZE.0, SOURCE_SIZE.1, HeadlessTargetOptions { format: wgpu::TextureFormat::Rgba16Float, with_depth: true, depth_format: wgpu::TextureFormat::Depth24Plus }).map_err(error)?;
        // The 8-bit picture the strokes read: an Rgba8UnormSrgb target, so its view DECODES to
        // linear values on sampling (PictureEncoding::Linear) - right for the strokes and for the
        // sprite batch that shows it; the scene is opaque (the sky), so straight = premultiplied.
        let ldr = graphics.create_headless_target(SOURCE_SIZE.0, SOURCE_SIZE.1, HeadlessTargetOptions { format: wgpu::TextureFormat::Rgba8UnormSrgb, with_depth: false, depth_format: wgpu::TextureFormat::Depth24Plus }).map_err(error)?;
        let mut tone_mapper = graphics.create_tone_mapper().map_err(error)?;
        tone_mapper.operator = ToneMapOperator::KhronosPbrNeutral;
        Ok(Scene3dGpu { renderer: graphics.create_model_renderer().map_err(error)?, skybox: graphics.create_skybox_renderer().map_err(error)?, tone_mapper, environment: graphics.default_environment().map_err(error)?, hdr, ldr, instances, archer: archer_index })
    }
```

The layer that draws it, only while the scene asks, on the frame's time:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
impl CanvasRenderer for Scene3dLayer {
    fn prepare(&mut self, context: &GpuContext, _target: &CanvasTarget) {
        self.shared.scene3d.borrow_mut().graphics = Some(GraphicsContext::wrap_gpu_context(context));
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        if !self.shared.want_scene3d.replace(false) {
            return;
        }
        let mut state = self.shared.scene3d.borrow_mut();
        let Some(graphics) = state.graphics.clone() else { return };
        if state.gpu.is_none() && state.failed.is_none() {
            match self.shared.models.borrow().as_ref() {
                Some(bytes) => match Scene3d::build(&graphics, bytes) {
                    Ok(gpu) => {
                        *self.shared.external.borrow_mut() = Some(ExternalPicture { view: gpu.ldr.color().view().clone(), size: SOURCE_SIZE, encoding: PictureEncoding::Linear });
                        state.gpu = Some(gpu);
                    }
                    Err(error) => state.failed = Some(error),
                },
                None => state.failed = Some("The 3D scene's models were not fetched.".to_string()),
            }
        }
        let time = frame.info.time;
        let Some(gpu) = state.gpu.as_mut() else { return };
        // The camera circles the clearing; the archer walks a small circle; both on the frame's time.
        let t = time as f32;
        let mut camera = Camera::new();
        camera.field_of_view = 50f32.to_radians();
        camera.position = Vec3::new((0.25 * t).cos() * 11.0, 4.5, (0.25 * t).sin() * 11.0);
        camera.target = Vec3::new(0.0, 1.5, 0.0);
        camera.near_plane = 0.1;
        camera.far_plane = 400.0;
        let walk = 0.5 * t;
        let archer = &mut gpu.instances[gpu.archer];
        archer.world = Mat4::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_y(-walk), Vec3::new(walk.cos() * 1.5, 0.0, walk.sin() * 1.5));
        archer.animation().update_to(time);
        let lighting = SceneLighting { environment: Some(gpu.environment.clone()), environment_intensity: 1.0, light_intensity: 2.8, light_direction: Vec3::new(-0.5, -1.0, -0.4).normalize(), ..SceneLighting::default() };
        let result: Result<(), GraphicsException> = (|| {
            let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
            {
                let mut pass = graphics_frame.begin_render_pass_to(&gpu.hdr.view(), Some(Color4::BLACK), Some(1.0))?;
                gpu.renderer.begin(&pass, &camera, Some(&lighting))?;
                for instance in &gpu.instances {
                    gpu.renderer.draw(instance)?;
                }
                gpu.renderer.end_opaque(&mut pass)?;
                gpu.skybox.draw(&mut pass, &camera, Some(&lighting))?;
                gpu.renderer.end_blended(&mut pass)?;
            }
            gpu.tone_mapper.apply(&mut graphics_frame, gpu.hdr.color(), &gpu.ldr.view())
        })();
        state.frames += 1;
        if let Err(error) = result {
            let text = error.to_string();
            if state.errors.len() < 10 && !state.errors.contains(&text) {
                state.errors.push(text);
            }
        }
        for error in graphics.take_errors() {
            let text = error.to_string();
            if state.errors.len() < 10 && !state.errors.contains(&text) {
                state.errors.push(text);
            }
        }
    }
}
```

**Watch for.**
- The texture must be on the canvas host's device, 2D, with texture-binding
  usage and a filterable format; a wrong view is a WebGPU validation error the
  crate cannot check for you.
- Values are clamped to 0..1: tone-map an HDR source into an 8-bit target
  first. Hand over an `Rgba8UnormSrgb` texture with `PictureEncoding::Linear`
  when the page also shows that texture; an `Rgba8Unorm` texture with
  `SrgbEncoded` is right for the strokes but looks washed out when drawn as a
  picture.
- Errors are collected (at most ten, no repeats), including the device's own
  through `graphics.take_errors()`, and shown in a read-out.
- Such a source is exact under seeking only because the camera and the
  animation are computed from `frame.info.time`.

**See also.** AGENT-README.txt, "LIVE COLOUR SOURCES AND PICTURE TARGETS"
(`StrokeColorSource::Texture`) and the graphics crate's "THE CONTEXT"; "Pick
stroke colours every frame from a live source" in
BLUEPRINTS-Animation-PaintingWithStrokeSets.md for how the strokes pick their
colours from this texture.

### Show an application texture over the frame with a sprite batch on a layer above

**When you want this.** Showing a texture the application rendered (here the
3D source) inside the 2D frame. An image shape can show a picture target but
not an application's texture, so a small graphics-crate layer above the
animation layer draws it, placed in the frame's calibrated units.

**The shape.** The layer's `prepare` wraps the device and makes a
`SpriteBatch`. Its `render` runs only when the scene set the flag this frame,
turns the frame rectangle into canvas pixels with
`CanvasCalibration::get_drawing_rect`, and draws the texture there in one
sprite batch pass that does not clear.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
/// Shows the 3D source's picture over the painting area when the scene asks for "the source
/// itself" (a layer ABOVE the catalogue's: an image shape cannot show an application's texture).
struct Scene3dDisplay {
    shared: Rc<LiveSources>,
    graphics: Option<GraphicsContext>,
    sprites: Option<SpriteBatch>,
}

impl CanvasRenderer for Scene3dDisplay {
    fn prepare(&mut self, context: &GpuContext, _target: &CanvasTarget) {
        let graphics = GraphicsContext::wrap_gpu_context(context);
        self.sprites = graphics.create_sprite_batch().ok();
        self.graphics = Some(graphics);
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        if !self.shared.show_scene3d.replace(false) {
            return;
        }
        let (Some(graphics), Some(sprites)) = (self.graphics.as_ref(), self.sprites.as_mut()) else { return };
        let state = self.shared.scene3d.borrow();
        let Some(gpu) = state.gpu.as_ref() else { return };
        let (width, height) = (frame.info.width as f32, frame.info.height as f32);
        let rect = CanvasCalibration::get_drawing_rect(width, height, (FRAME_WIDTH, FRAME_HEIGHT));
        let scale = rect.width / FRAME_WIDTH as f32;
        let place = codebrix_webgpu_graphics::RectangleF::new(rect.x + AREA.x * scale, rect.y + AREA.y * scale, AREA.width * scale, AREA.height * scale);
        let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
        let result: Result<(), GraphicsException> = (|| {
            let mut pass = graphics_frame.begin_render_pass(None, None)?;
            sprites.begin(&pass, SpriteBatchBeginOptions::default())?;
            sprites.draw(gpu.ldr.color(), place, Color4::WHITE);
            sprites.end(&mut pass)
        })();
        let _ = result;
    }
}
```

**See also.** "Render a 3D scene of the graphics crate into a texture the
animation crate reads".

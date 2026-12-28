# CodeBrix.WebPlatform.WebGpu Blueprints: Drawing and shaders

These recipes cover drawing on a WebGPU canvas below the level of a scene: a
layer written with raw wgpu that prepares its pipeline once and draws every
frame, WGSL that makes its vertices in the shader and packs its uniforms the
way the GPU expects, a translucent layer blended over the ones below, a
uniform block shared between shaders of your own, every built-in shader
compiled in the visitor's browser with the compiler's messages listed, and a
buffer read back while a pipeline's verdict is awaited and an error is caught
in a scope. The input recipes handle pointer, wheel and keys in a layer, claim
keys from the page, lock the pointer for relative movement and treat a
cancelled pointer as no click.

The middle of the file is textures and 2D drawing: a textured, indexed quad
through the graphics library's resources, the SpriteBatch drawing sprites and
shapes in CSS pixels, a texture atlas made in code that mipmaps cleanly,
linear and nearest filtering, animated textures and a procedural texture drawn
once on the GPU. Then text: fonts fetched from the backend, laid out once into
a glyph atlas and drawn crisp, coloured, turned, scaled and wrapped in a box.
The last group records objects into a render bundle, moves particles in a
compute pass that decides an indirect draw's count, reads results back from a
task and times passes with timestamp queries.

Reach for this file when a layer has to draw something the graphics library's
scene recipes do not cover, or when you want to know what the library does
underneath before you use it.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Write a layer with raw wgpu: prepare once, draw every frame](#write-a-layer-with-raw-wgpu-prepare-once-draw-every-frame)
- [Write WGSL that makes its vertices in the shader and packs a 16-byte uniform block](#write-wgsl-that-makes-its-vertices-in-the-shader-and-packs-a-16-byte-uniform-block)
- [Blend a translucent layer over the layers below](#blend-a-translucent-layer-over-the-layers-below)
- [Share one uniform block between your own WGSL shaders](#share-one-uniform-block-between-your-own-wgsl-shaders)
- [Compile every built-in shader in this browser and list the compiler's messages](#compile-every-built-in-shader-in-this-browser-and-list-the-compilers-messages)
- [Read a buffer back from the GPU, await a pipeline's verdict, and catch an error in a scope](#read-a-buffer-back-from-the-gpu-await-a-pipelines-verdict-and-catch-an-error-in-a-scope)
- [Handle pointer, wheel and keys in a layer](#handle-pointer-wheel-and-keys-in-a-layer)
- [Claim keys so the canvas keeps them from the page](#claim-keys-so-the-canvas-keeps-them-from-the-page)
- [Lock the pointer to the canvas and read relative movement](#lock-the-pointer-to-the-canvas-and-read-relative-movement)
- [Treat a cancelled pointer as no click](#treat-a-cancelled-pointer-as-no-click)
- [Build a textured, indexed quad through the graphics library's resources](#build-a-textured-indexed-quad-through-the-graphics-librarys-resources)
- [Draw sprites and shapes with a SpriteBatch in CSS pixels](#draw-sprites-and-shapes-with-a-spritebatch-in-css-pixels)
- [Make a texture atlas in code with anti-aliased edges that mipmap cleanly](#make-a-texture-atlas-in-code-with-anti-aliased-edges-that-mipmap-cleanly)
- [Switch a sprite batch between linear and nearest filtering](#switch-a-sprite-batch-between-linear-and-nearest-filtering)
- [Play animated textures: a texture array, or frames streamed through a ring](#play-animated-textures-a-texture-array-or-frames-streamed-through-a-ring)
- [Draw a procedural texture once on the GPU and mipmap it](#draw-a-procedural-texture-once-on-the-gpu-and-mipmap-it)
- [Fetch fonts from the backend as bytes and read them for GPU text](#fetch-fonts-from-the-backend-as-bytes-and-read-them-for-gpu-text)
- [Lay text out once into a glyph atlas and draw it crisp through a sprite batch](#lay-text-out-once-into-a-glyph-atlas-and-draw-it-crisp-through-a-sprite-batch)
- [Colour, centre, turn and scale laid-out text yourself](#colour-centre-turn-and-scale-laid-out-text-yourself)
- [Wrap a paragraph in a box, aligned left, right or centred](#wrap-a-paragraph-in-a-box-aligned-left-right-or-centred)
- [Record a ring of objects once into a render bundle and replay it every frame](#record-a-ring-of-objects-once-into-a-render-bundle-and-replay-it-every-frame)
- [Move particles in a compute pass and let it decide the indirect draw's count](#move-particles-in-a-compute-pass-and-let-it-decide-the-indirect-draws-count)
- [Read GPU results back periodically from a task the layer hands its buffers to](#read-gpu-results-back-periodically-from-a-task-the-layer-hands-its-buffers-to)
- [Time GPU passes with timestamp queries where the browser grants them](#time-gpu-passes-with-timestamp-queries-where-the-browser-grants-them)

## Related blueprints

- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - the device, the canvas host and the layers these recipes draw into
- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - the graphics library's meshes, cameras and models built on the same resources
- [BLUEPRINTS-LightingAndEffects.md](BLUEPRINTS-LightingAndEffects.md) - HDR, lights, particles and water from the graphics library
- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - text drawn by the animation library instead of a glyph atlas of your own
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Raw wgpu layers and WGSL

### Write a layer with raw wgpu: prepare once, draw every frame

**When you want this.** You want full control: your own WGSL, your own
pipeline, drawing straight into the canvas host's frame with `wgpu`, with no
graphics library in between.

**The shape.** A struct implements `CanvasRenderer`. `prepare` runs once
before the first frame and builds the pipeline for `target.format`; `resize`
is told the surface size; `render` writes uniforms through the frame's queue
and records a render pass into the frame's one encoder, LOADING the target
(the host has already cleared it). GPU objects live in an `Option` filled by
`prepare`, so `render` returns early until they exist.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
impl CanvasRenderer for TriangleRenderer {
    fn prepare(&mut self, context: &GpuContext, target: &CanvasTarget) {
        let device = context.device();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("triangle shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("triangle.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("triangle pipeline"),
            // The layout comes from the shader (one uniform block in group 0).
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target.format,
                    // Opaque: it replaces what is under it (the host's clear).
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("triangle uniforms"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("triangle bind group"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });
        self.gpu = Some(Gpu { pipeline, uniforms, bind_group });
    }

    fn resize(&mut self, _context: &GpuContext, width: u32, height: u32) {
        self.aspect = width.max(1) as f32 / height.max(1) as f32;
    }
```

The frame's render pass loads what the host cleared and stores it:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
        let values = [self.angle, self.scale, self.aspect, frame.info.time as f32, if lit { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0];
        let mut bytes = [0u8; 32];
        for (chunk, value) in bytes.chunks_exact_mut(4).zip(values) {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        frame.context.queue().write_buffer(&gpu.uniforms, 0, &bytes);

        {
            let mut pass = frame.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("triangle pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: frame.view,
                    depth_slice: None,
                    resolve_target: None,
                    // A layer loads the target: the host has cleared it.
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, &gpu.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        self.frames.set(frame.info.number);
        self.publish_view();
    }
```

**Watch for.**
- A layer never clears: `LoadOp::Load`, always. The host clears once to
  `clear_color` before the first layer.
- Read what you need from `frame` (its `info`, `context`, `view`) before the
  render pass borrows `frame.encoder`; the inner block above ends the pass
  before the signals are set.
- `layout: None` lets wgpu derive the bind group layout from the shader;
  `pipeline.get_bind_group_layout(0)` then gives it back for the bind group.
- Never submit or present: the host submits the one encoder after the last
  layer and presents.

**See also.** AGENT-README.txt, THE CANVAS HOST ("A RENDERER (a layer)" and
"THE FRAME").

### Write WGSL that makes its vertices in the shader and packs a 16-byte uniform block

**When you want this.** A small shape - a triangle, a full-screen or screen
quad - needs no vertex buffer at all; the corners come from
`@builtin(vertex_index)`, and a few numbers arrive in one uniform block.

**The shape.** The shader keeps a fixed corner array; the uniform block is
padded to a multiple of 16 bytes; the Rust side writes the same number of
`f32` values as little-endian bytes. Colours are LINEAR - the canvas's sRGB
view encodes them.

**Code.**

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.wgsl
struct Scene {
    // Rotation in radians.
    angle: f32,
    // Size factor (1 = the triangle's natural size).
    scale: f32,
    // The surface's width divided by its height.
    aspect: f32,
    // The canvas clock's time, in seconds.
    time: f32,
    // 0 before the clock's "title in" point, 1 from it on.
    lit: f32,
    // Padding to the uniform block's 16-byte size steps.
    unused_1: f32,
    unused_2: f32,
    unused_3: f32,
};

@group(0) @binding(0) var<uniform> scene: Scene;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(0.0, 0.8),
        vec2<f32>(-0.7, -0.45),
        vec2<f32>(0.7, -0.45),
    );
    var colors = array<vec3<f32>, 3>(
        vec3<f32>(1.0, 0.25, 0.3),
        vec3<f32>(0.2, 0.85, 0.4),
        vec3<f32>(0.25, 0.45, 1.0),
    );
    let c = cos(scene.angle);
    let s = sin(scene.angle);
    let p = corners[index] * scene.scale;
    let turned = vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
    // Keep the triangle's shape: shrink the longer side of the surface to the shorter one.
    let fitted = vec2<f32>(turned.x * min(1.0, 1.0 / scene.aspect), turned.y * min(1.0, scene.aspect));
    var out: VertexOut;
    out.position = vec4<f32>(fitted, 0.0, 1.0);
    let pulse = 0.7 + 0.3 * sin(scene.time * 2.0 + f32(index) * 2.094);
    out.color = mix(colors[index] * pulse, vec3<f32>(1.0, 1.0, 1.0), 0.35 * scene.lit);
    return out;
}
```

The shader is compiled in from the source tree with `include_str!` (see
"Write a layer with raw wgpu: prepare once, draw every frame"), so it ships
inside the WebAssembly file.

**Watch for.** Never sRGB-encode in a shader: the target format is the sRGB
form of the browser's canvas format, and the view encodes on write.

### Blend a translucent layer over the layers below

**When you want this.** A layer draws something see-through over what lower
layers drew, and the result must match what every other crate on the same
canvas does.

**The shape.** The host decides the convention: colour is linear and
PREMULTIPLIED by alpha. A translucent layer's pipeline blends with
`PREMULTIPLIED_ALPHA_BLENDING` and its shader returns premultiplied colour
(the Rust side multiplies before upload); an opaque layer uses `REPLACE`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/overlay.rs
                targets: &[Some(wgpu::ColorTargetState {
                    format: target.format,
                    // The host's convention: premultiplied colour, premultiplied blending.
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/overlay.rs
        let x = GLIDE_REACH * (frame.info.time * GLIDE_SPEED).sin() as f32;
        let half = [HALF_SIZE * (1.0 / self.aspect).min(1.0), HALF_SIZE * self.aspect.min(1.0)];
        let alpha = if *self.solid.peek() { SOLID_ALPHA } else { ALPHA };
        let values = [x, 0.0, half[0], half[1], COLOR[0] * alpha, COLOR[1] * alpha, COLOR[2] * alpha, alpha];
```

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/overlay.wgsl
struct Overlay {
    // The square's centre, in clip space (x, y).
    center: vec2<f32>,
    // Half the square's side, in clip space (x, y: kept square on any canvas).
    half_size: vec2<f32>,
    // Its colour, linear and premultiplied by its alpha.
    color: vec4<f32>,
};
```

**Watch for.** Read a Dioxus signal inside `render` with `peek()`, as every
layer in the sample does: `render` runs outside any component, and `peek`
reads the value without subscribing to it.

### Share one uniform block between your own WGSL shaders

**When you want this.** Several shaders of your own (a compute pass, a
bundle, a particle draw) need the same per-frame values: the view-projection
matrix, the camera's axes, the time.

**The shape.** A `#[repr(C)]` Rust struct marked `bytemuck::Pod` mirrors the
WGSL `Globals` struct field for field (all vec4-sized, so no padding); one
uniform buffer of its size is bound at group 0 binding 0 by every pipeline,
and `write_value` fills it once per frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
/// The uniform block of the three shaders (`Globals` in the .wgsl files).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Globals {
    view_proj: [f32; 16],
    camera_right: [f32; 4],
    camera_up: [f32; 4],
    time: [f32; 4],
}

// SAFETY: 28 f32 fields, #[repr(C)], no padding: every bit pattern is a valid value.
unsafe impl bytemuck::Zeroable for Globals {}
// SAFETY: as above; the type is Copy and 'static.
unsafe impl bytemuck::Pod for Globals {}
```

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_particles.wgsl
struct Globals {
    view_proj: mat4x4<f32>,
    camera_right: vec4<f32>,
    camera_up: vec4<f32>,
    time: vec4<f32>,
};
```

Each frame the camera's axes and matrix are worked out and written:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
            let forward = self.camera.forward();
            let right = forward.cross(Vec3::Y).normalize_or_zero();
            let up = right.cross(forward).normalize_or_zero();
            let view_proj: Mat4 = self.camera.get_view_projection_matrix(aspect);
            let globals = Globals { view_proj: view_proj.to_cols_array(), camera_right: right.extend(0.0).to_array(), camera_up: up.extend(0.0).to_array(), time: [time as f32, PARTICLES as f32, 0.0, 0.0] };
            if let Err(error) = gpu.globals.write_value(&globals, 0) {
                failures.push(error.to_string());
            }
```

**Watch for.** Keep every field a multiple of 16 bytes (a `vec3` in a
uniform block is padded to 16): `vec4`s with an unused component are the simplest
way to keep Rust and WGSL in step.

### Compile every built-in shader in this browser and list the compiler's messages

**When you want this.** Each browser compiles WGSL itself, so a shader that
compiles in one may warn or fail in another. A page that compiles every
shader the graphics crate ships - every feature combination of the PBR model
shader, the effects' and the water's shaders included - and lists what the
compiler said is the first thing to open in a new browser.

**The shape.** `BuiltInShaderSource::all(PbrFeatures::every_shader_variant())`
names the renderers' shaders with their sources; `EffectShaders::all()` and
`WaterShaders::all()` list the effects' and the water's apart, so the page joins
the three. A task spawned once from `use_hook` awaits `try_create_shader` for
each (Ok carries the warnings, Err the errors with line and column) and appends
the results to a signal in batches, so the list fills as it goes. At the end, `take_errors()` collects anything
WebGPU reported outside the checked calls.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/shader_scene.rs
fn every_shader() -> Vec<BuiltInShaderSource> {
    let mut sources = BuiltInShaderSource::all(PbrFeatures::every_shader_variant());
    let listed_apart = EffectShaders::all().into_iter().chain(WaterShaders::all());
    sources.extend(listed_apart.map(|(name, source)| BuiltInShaderSource { name: name.to_string(), source: source.to_string() }));
    sources
}

#[component]
pub fn ShaderScene(context: GpuContext) -> Element {
    let mut results = use_signal(Vec::<Compiled>::new);
    let mut done = use_signal(|| false);
    let mut uncaptured = use_signal(Vec::<String>::new);
    let total = use_hook(|| every_shader().len());
    use_hook(move || {
        let graphics = GraphicsContext::wrap_gpu_context(&context);
        spawn(async move {
            let mut batch = Vec::new();
            for source in every_shader() {
                let lines = source.source.lines().count();
                let row = match graphics.try_create_shader(&source.source, Some(&source.name)).await {
                    Ok((_shader, diagnostics)) => Compiled {
                        name: source.name.clone(),
                        lines,
                        ok: true,
                        warnings: diagnostics.count(ShaderMessageKind::Warning),
                        messages: diagnostics.to_string(),
                    },
                    Err(error) => Compiled { name: source.name.clone(), lines, ok: false, warnings: 0, messages: error.diagnostics().to_string() },
                };
                batch.push(row);
                if batch.len() >= BATCH {
                    results.write().append(&mut batch);
                }
            }
            results.write().append(&mut batch);
            uncaptured.set(graphics.take_errors().iter().map(ToString::to_string).collect());
            done.set(true);
        });
    });
```

**Watch for.**
- The same `try_create_shader(..).await` is how to check a shader of your own:
  `create_shader` returns at once and any compile error only arrives later
  through `take_errors()`.
- Batching the signal writes keeps the table from rendering again for every
  one of the many results.

**See also.** AGENT-README.txt, "THE ONE DELIBERATE DIFFERENCE: A BROWSER
CANNOT WAIT" and the shaders module section (`BuiltInShaderSource`,
`EffectShaders`, `WaterShaders`).

### Read a buffer back from the GPU, await a pipeline's verdict, and catch an error in a scope

**When you want this.** A browser cannot block, so anything that needs
WebGPU's answer at once - data read back, "did this pipeline really build",
"is this call valid" - is awaited.

**The shape.** Three async helpers run in one task spawned from `use_hook`:
`buffer.read::<T>(count, offset).await` reads a storage buffer back;
`RenderPipelineBuilder::build_checked().await` returns WebGPU's verdict on a
pipeline; `graphics.validate(|g| ...).await` runs calls inside an error scope
and returns the error instead of letting it reach `take_errors()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad_scene.rs
    {
        let graphics = graphics.clone();
        use_hook(move || {
            spawn(async move {
                readback.set(read_back(&graphics).await);
                pipeline_check.set(check_pipeline(&graphics).await);
                validate_check.set(check_validation_error(&graphics).await);
            });
        });
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad_scene.rs
/// Writes a storage buffer, reads it back, and says whether the values came back unchanged.
async fn read_back(graphics: &GraphicsContext) -> String {
    let buffer = match graphics.create_storage_buffer_from(&READBACK, Some("readback check")) {
        Ok(buffer) => buffer,
        Err(error) => return format!("FAILED: {error}"),
    };
    match buffer.read::<u32>(None, 0).await {
        Ok(values) if values == READBACK => format!("ok ({})", values.iter().map(|v| format!("{v:#x}")).collect::<Vec<_>>().join(", ")),
        Ok(values) => format!("FAILED: read {values:?}"),
        Err(error) => format!("FAILED: {error}"),
    }
}

/// Builds the quad's pipeline once more, for an sRGB target, and awaits WebGPU's verdict.
async fn check_pipeline(graphics: &GraphicsContext) -> String {
    let shader = match graphics.try_create_shader(BuiltInShaders::SPRITE, Some("sprite (checked)")).await {
        Ok((shader, _)) => shader,
        Err(error) => return format!("FAILED: {error}"),
    };
    let globals = graphics.create_bind_group_layout(None, &[BindingLayoutEntry::uniform(0, wgpu::ShaderStages::VERTEX)]);
    let material = graphics.create_bind_group_layout(None, &[BindingLayoutEntry::texture(0, wgpu::ShaderStages::FRAGMENT), BindingLayoutEntry::sampler(1, wgpu::ShaderStages::FRAGMENT)]);
    match pipeline_builder(graphics, &shader, wgpu::TextureFormat::Rgba8UnormSrgb, &globals, &material).build_checked().await {
        Ok(_) => "ok".to_string(),
        Err(error) => format!("FAILED: {error}"),
    }
}

/// Asks for a buffer WebGPU refuses (map-read together with uniform) inside `validate`, and says
/// whether the refusal came back as an error (it must) rather than as an uncaptured error.
async fn check_validation_error(graphics: &GraphicsContext) -> String {
    let result = graphics.validate(|g| g.create_buffer(16, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::UNIFORM, Some("refused on purpose"))).await;
    let leaked = graphics.take_errors().len();
    match result {
        Err(_) if leaked == 0 => "ok (the validation error was returned)".to_string(),
        Err(_) => format!("FAILED: returned, but {leaked} error(s) also reached take_errors"),
        Ok(_) => "FAILED: no error was returned".to_string(),
    }
}
```

**Watch for.** An error caught by `validate` belongs to its scope and reaches
no `take_errors()` subscription; outside a scope, a factory returns its object
at once and a later validation error is queued.

**See also.** AGENT-README.txt, "THE ONE DELIBERATE DIFFERENCE: A BROWSER
CANNOT WAIT".

## Input on the canvas

### Handle pointer, wheel and keys in a layer

**When you want this.** A layer reacts to drags, the wheel and keys on its
canvas.

**The shape.** `CanvasRenderer::input` is handed every `CanvasInput` of the
canvas (every layer gets every event, in order). Match each variant with `..`
so fields added later do not break the match. A drag is a `PointerMove` with
`pressed: true` and its own `dx`/`dy`; the wheel's `delta_y` is positive
towards the visitor; `key` is what the key means, `code` its physical place.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
    /// Drag: turn (left and right). Wheel: scale. Keys: arrow left and right turn (five times as
    /// far with Shift held), arrow up and down, + and -, or Page Up and Page Down scale, the
    /// space bar starts and stops the spin, r resets.
    fn input(&mut self, input: &CanvasInput) {
        match input {
            // The content follows the pointer: a drag to the right turns the triangle
            // counter-clockwise (the angle grows), so its wide lower part moves with the pointer.
            CanvasInput::PointerMove { dx, pressed: true, .. } => self.angle += *dx as f32 * 0.01,
            CanvasInput::Wheel { delta_y, .. } => self.rescale((-*delta_y as f32 * 0.0015).exp()),
            CanvasInput::KeyDown { key, modifiers, .. } => match key.as_str() {
                "ArrowLeft" => self.angle += turn_step(*modifiers),
                "ArrowRight" => self.angle -= turn_step(*modifiers),
                "ArrowUp" | "+" | "=" | "PageUp" => self.rescale(1.1),
                "ArrowDown" | "-" | "PageDown" => self.rescale(1.0 / 1.1),
                " " => self.spinning = !self.spinning,
                "r" | "R" => {
                    self.angle = 0.0;
                    self.scale = 1.0;
                    self.spinning = true;
                }
                _ => return,
            },
            _ => return,
        }
        self.publish_view();
    }
```

**Watch for.**
- The canvas takes the focus when pressed; keys reach layers only while it has
  it. While it does, the arrow keys and space bar do not scroll the page.
- An exponential of the wheel delta gives a zoom that feels the same in both
  directions; clamp the result.
- Use `code` (physical key) for game-style bindings, `key` for what the
  visitor typed.

**See also.** AGENT-README.txt, THE CANVAS HOST (`CanvasInput`, THE KEYS).

### Claim keys so the canvas keeps them from the page

**When you want this.** A layer uses keys the browser would otherwise act on -
Page Up/Down scroll, Tab moves focus, `/` opens a find bar.

**The shape.** The layer holds a `KeyClaims` built from physical key codes and
answers `claims_key` from it. The host asks every layer before the press
reaches any `input`; a claim stops only the browser's default action, and
every layer still gets the `KeyDown`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
/// The keys the triangle claims, by physical code: they scale it instead of scrolling the page.
pub const CLAIMED_KEYS: [&str; 2] = ["PageUp", "PageDown"];
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
    pub fn new(frames: Signal<u64>, view: Signal<View>, lit_at: Signal<Option<u64>>) -> TriangleRenderer {
        TriangleRenderer { gpu: None, angle: 0.0, scale: 1.0, spinning: true, aspect: 1.0, frames, view, lit_at, claims: KeyClaims::of(CLAIMED_KEYS) }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/triangle.rs
    /// Page Up and Page Down are this layer's: the canvas keeps them from the page.
    fn claims_key(&mut self, code: &str, modifiers: ModifierKeys) -> bool {
        self.claims.claims(code, modifiers)
    }
```

**Watch for.** `KeyClaims` keeps the browser's shortcuts by default: with Ctrl
or Meta held, and for F5, F11 and F12, no claim applies. Key releases are
never kept from the page.

### Lock the pointer to the canvas and read relative movement

**When you want this.** Mouse-look or any control that needs movement without
the pointer leaving the canvas.

**The shape.** A button's click handler (a user action) asks the canvas
element for the pointer lock through `web_sys`; Esc lets go. While locked,
every `PointerMove` carries the browser's own `movement_x`/`movement_y` and
`pointer_locked: true` (the position, and so `dx`/`dy`, stand still).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
/// Asks the browser to lock the pointer to the Layers scene's canvas (from the button's click, a
/// user action; Esc lets go). The canvas's moves then carry the browser's movement values while
/// the position stands still.
fn lock_pointer_to_canvas() {
    if let Some(canvas) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("webgpu-canvas")) {
        canvas.request_pointer_lock();
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/input_readout.rs
            CanvasInput::PointerMove { movement_x, movement_y, pointer_locked, .. } => {
                seen.movement = (*movement_x, *movement_y);
                seen.locked = *pointer_locked;
                if *pointer_locked {
                    seen.locked_total = (seen.locked_total.0 + movement_x, seen.locked_total.1 + movement_y);
                    seen.locked_moves += 1;
                }
            }
```

**Watch for.** The canvas receives locked moves only when the canvas itself is
the locked element. The units are the browser's (CSS pixels in most, device
pixels in some), so give mouse-look a sensitivity setting.

### Treat a cancelled pointer as no click

**When you want this.** A touch is taken over by a browser gesture or a pen
leaves its range: the drag must end, but nothing should count as a tap or
click.

**The shape.** The browser's `pointercancel` arrives as `PointerUp` with
`cancelled: true`. End the drag on every `PointerUp`; act on a release only
when `cancelled` is false.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/input_readout.rs
            CanvasInput::PointerUp { cancelled, .. } => {
                seen.releases += 1;
                if *cancelled {
                    seen.cancels += 1;
                }
                seen.last_cancelled = Some(*cancelled);
            }
```

That read-out only counts releases and cancels. A layer that acts on a click
takes the press position on `PointerDown` and, on any `PointerUp`, clears it;
it acts only when the release was not cancelled and the pointer barely moved:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/picking.rs
            CanvasInput::PointerUp { x, y, cancelled, .. } => {
                // A click (not a drag, and not a pointer the browser cancelled) picks.
                if let Some((x0, y0)) = self.pressed_at.take() {
                    if !*cancelled && (x - x0).abs() < 4.0 && (y - y0).abs() < 4.0 {
```

**Watch for.** `cancelled` is a field of `PointerUp`, not a variant of its
own: a match that ends drags on every `PointerUp` goes on ending them on a
cancel. Only the code that counts a click, tap or drop has to look at it.

**See also.** "Pick the model under the pointer with a ray" in
BLUEPRINTS-ScenesAndModels.md; "Burst particles where the visitor clicks on the
ground" in BLUEPRINTS-LightingAndEffects.md;
AGENT-README.txt, "A CANCELLED POINTER".

## Textures and sprites

### Build a textured, indexed quad through the graphics library's resources

**When you want this.** You want buffers, a mipmapped texture, a sampler, bind
groups and a pipeline without hand-writing every wgpu descriptor - here with
the library's built-in sprite shader.

**The shape.** A `#[repr(C)]` vertex type implements `bytemuck::Pod` and the
library's `VertexType` (its layout, attribute by attribute). `prepare` calls a
`create_gpu` helper that makes everything from the `GraphicsContext`'s
factories and returns `Result`, so one `?` chain covers every failure.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad.rs
/// One corner of the quad, as the built-in sprite shader reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct QuadVertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    textured: f32,
}

// SAFETY: nine f32 fields with #[repr(C)] and no padding: every bit pattern is a valid value.
unsafe impl bytemuck::Zeroable for QuadVertex {}
// SAFETY: as above; the type is Copy and 'static.
unsafe impl bytemuck::Pod for QuadVertex {}

impl VertexType for QuadVertex {
    fn vertex_layout(options: VertexLayoutOptions) -> VertexLayout {
        VertexLayout::describe(options)
            .add(wgpu::VertexFormat::Float32x2)
            .add(wgpu::VertexFormat::Float32x2)
            .add(wgpu::VertexFormat::Float32x4)
            .add(wgpu::VertexFormat::Float32)
            .build(std::mem::size_of::<QuadVertex>() as u64)
    }
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad.rs
/// Makes everything the quad draws with, for colour target `format`.
fn create_gpu(graphics: &GraphicsContext, format: wgpu::TextureFormat) -> Result<Gpu, GraphicsException> {
    let shader = graphics.create_shader(BuiltInShaders::SPRITE, Some("sprite (built-in)"));
    let globals_layout = graphics.create_bind_group_layout(Some("quad globals"), &[BindingLayoutEntry::uniform(0, wgpu::ShaderStages::VERTEX)]);
    let material_layout = graphics.create_bind_group_layout(Some("quad material"), &[BindingLayoutEntry::texture(0, wgpu::ShaderStages::FRAGMENT), BindingLayoutEntry::sampler(1, wgpu::ShaderStages::FRAGMENT)]);
    let pipeline = pipeline_builder(graphics, &shader, format, &globals_layout, &material_layout).build()?;
    let vertices = graphics.create_vertex_buffer(&corners(), Some("quad vertices"))?;
    let indices = graphics.create_index_buffer_u16(&[0, 1, 2, 0, 2, 3], Some("quad indices"))?;
    let uniforms = graphics.create_uniform_buffer_from(&glam::Mat4::IDENTITY, Some("quad globals"))?;
    let texture = graphics.create_texture_from_rgba(TEXTURE_SIZE, TEXTURE_SIZE, &texture_pixels(TEXTURE_SIZE), RgbaTextureOptions { mipmaps: true, srgb: true, label: Some("quad texture".to_string()) })?;
    let sampler = graphics.create_sampler(&SamplerDescription::linear_clamp());
    let globals = graphics.create_bind_group(&globals_layout, Some("quad globals"), &[BindingEntry::for_buffer(0, &uniforms)]);
    let material = graphics.create_bind_group(&material_layout, Some("quad material"), &[BindingEntry::for_texture(0, &texture), BindingEntry::for_sampler(1, &sampler)]);
    Ok(Gpu { pipeline, vertices, indices, uniforms, globals, material })
}

/// The quad's pipeline: the sprite shader, one vertex buffer of [`QuadVertex`], premultiplied
/// blending into `format` (the canvas host's convention), the two bind-group layouts.
pub fn pipeline_builder(graphics: &GraphicsContext, shader: &codebrix_webgpu_graphics::GpuShader, format: wgpu::TextureFormat, globals: &codebrix_webgpu_graphics::GpuBindGroupLayout, material: &codebrix_webgpu_graphics::GpuBindGroupLayout) -> codebrix_webgpu_graphics::RenderPipelineBuilder {
    graphics
        .create_render_pipeline(shader)
        .with_vertex_buffer_of::<QuadVertex>(VertexLayoutOptions::default())
        .with_color_target(format, ColorTargetOptions::blended(BlendPreset::PremultipliedAlpha))
        .with_bind_group_layouts(&[globals, material])
        .with_label("textured quad")
}
```

Each frame, the transform goes into the uniform buffer with `write_value`:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/quad.rs
        let angle = (frame.info.time * SPIN_SPEED) as f32 + self.drag_angle;
        let number = frame.info.number;
        let fit = glam::Vec3::new((1.0 / self.aspect).min(1.0), self.aspect.min(1.0), 1.0);
        let transform = glam::Mat4::from_scale(fit) * glam::Mat4::from_rotation_z(angle);
        let graphics = self.graphics.clone();
        let mut failure = None;
        if let Some(gpu) = self.gpu.as_ref() {
            if let Err(error) = gpu.uniforms.write_value(&transform, 0) {
                failure = Some(error.to_string());
            }
```

**Watch for.**
- `bytemuck` is re-exported by the graphics crate
  (`codebrix_webgpu_graphics::bytemuck`), and `glam` by codebrix-webgpu: the
  frontend's Cargo.toml names neither.
- `srgb: true` is for colour images; data textures (normals,
  metallic-roughness) use `false`. `mipmaps: true` builds the whole chain on
  the CPU.
- The angle is the clock's time times a speed plus a drag offset: a pause or
  seek of the clock moves it exactly, and the drag survives.

### Draw sprites and shapes with a SpriteBatch in CSS pixels

**When you want this.** 2D drawing on a GPU canvas - images from an atlas,
tinted, rotated, scaled and layered, plus rectangles, lines, triangles and
circles - in one or a few draw calls.

**The shape.** The layer makes a `SpriteBatch` and its atlas texture in
`prepare`. Each frame: begin a graphics frame and a loading pass, `begin` the
batch with an initial transform that scales CSS pixels to surface pixels,
collect the items, and `end` the batch with the same pass. Items are drawn in
the order they were added; the batch records one indexed draw per run of one
texture, and shapes never break a run.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
    fn prepare(&mut self, _context: &GpuContext, _target: &CanvasTarget) {
        let made: Result<(SpriteBatch, GpuTexture), GraphicsException> = (|| {
            let batch = SpriteBatch::new(&self.graphics)?;
            let atlas = self.graphics.create_texture_from_rgba(CELL * 4, CELL, &atlas_pixels(), RgbaTextureOptions { mipmaps: true, srgb: true, label: Some("sprite atlas".to_string()) })?;
            Ok((batch, atlas))
        })();
        match made {
            Ok(gpu) => self.gpu = Some(gpu),
            Err(error) => self.report(error.to_string()),
        }
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
        if let Some((batch, atlas)) = self.gpu.as_mut() {
            atlas_size = (atlas.width(), atlas.height(), atlas.mip_level_count());
            batch.set_use_nearest_filtering(nearest);
            let mut graphics_frame = graphics.begin_canvas_frame(frame, None);
            // None: LOAD what the host and the layers below drew; a layer never clears.
            match graphics_frame.begin_render_pass(None, None) {
                Ok(mut pass) => {
                    let options = SpriteBatchBeginOptions { transform: Affine2::from_scale(Vec2::splat(ratio)), blend: BlendPreset::AlphaBlend };
                    if let Err(error) = batch.begin(&pass, options) {
                        failures.push(error.to_string());
                    }
                    arrow = SpritesRenderer::collect(batch, atlas, time as f32, width, height);
                    if let Err(error) = batch.end(&mut pass) {
                        failures.push(error.to_string());
                    }
                    counts = (batch.last_draw_call_count(), batch.last_quad_count());
                }
                Err(error) => failures.push(error.to_string()),
            };
        }
```

The items: atlas cells by source rectangle with a tint, a sprite rotated about
an origin and scaled, ordering by drawing order, a group turned through the
transform stack, and shapes:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
        // TINT and SOURCE RECTANGLES: the four cells of the atlas in a row, each tinted with a
        // colour that cycles round the hue circle.
        let size = (height * 0.16).clamp(32.0, 96.0);
        for index in 0..4 {
            let destination = RectangleF::new(36.0 + index as f32 * (size + 12.0), 36.0, size, size);
            batch.draw_region(atlas, destination, cell(index), hue(time * 0.1 + index as f32 * 0.25));
        }

        // ROTATION, SCALE AND ORIGIN: the arrow turns about its centre and breathes; the star
        // turns the other way about its top-left corner.
        let arrow_angle = time * 0.9;
        let breathe = 1.0 + 0.35 * (time * 1.7).sin();
        let centre = Vec2::new(width * 0.5, height * 0.55);
        batch.draw_rotated(atlas, centre, cell(2), Color4::new(1.0, 0.85, 0.3, 1.0), arrow_angle, Vec2::splat(CELL as f32 / 2.0), Vec2::splat(breathe * size / CELL as f32 * 1.4));
        batch.draw_rotated(atlas, Vec2::new(width * 0.5, height * 0.25), cell(1), Color4::new(0.6, 0.9, 1.0, 1.0), -time * 0.6, Vec2::ZERO, Vec2::splat(STAR_SIDE / CELL as f32));
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
        // THE TRANSFORM STACK: a ring of small squares, turned as one group about its centre.
        let ring_centre = Vec2::new(width * 0.2, height * 0.68);
        batch.push_transform(Affine2::from_translation(ring_centre) * Affine2::from_angle(time * 0.5));
        for index in 0..8 {
            let angle = index as f32 * std::f32::consts::TAU / 8.0;
            let p = Vec2::new(angle.cos(), angle.sin()) * size * 0.6;
            batch.fill_rectangle(RectangleF::new(p.x - 6.0, p.y - 6.0, 12.0, 12.0), hue(index as f32 / 8.0));
        }
        let _ = batch.pop_transform();

        // SHAPES: a clock face of lines, a triangle, a filled circle orbiting a ring.
        let clock = Vec2::new(width * 0.2, height * 0.68);
        batch.draw_circle(clock, size * 0.9, Color4::new(0.5, 0.55, 0.7, 1.0), CircleOptions { thickness: 3.0, segments: 0 });
        let hand = Vec2::new((time * 1.2).cos(), (time * 1.2).sin()) * size * 0.4;
        batch.draw_line(clock, clock + hand, Color4::WHITE, 4.0);
        batch.draw_line(clock, clock + Vec2::new(-hand.y, hand.x) * 0.6, Color4::new(1.0, 0.6, 0.2, 1.0), 3.0);
        let orbit = Vec2::new(width * 0.5, height * 0.55) + Vec2::new((time * 0.7).cos(), (time * 0.7).sin()) * size * 1.6;
        batch.fill_circle(orbit, size * 0.15, Color4::new(0.95, 0.35, 0.75, 1.0), 0);
        let tri = Vec2::new(width * 0.84, height * 0.18);
        batch.fill_triangle(tri, tri + Vec2::new(size * 0.6, size * 0.5), tri + Vec2::new(-size * 0.2, size * 0.6), hue(time * 0.05 + 0.5));
        arrow_angle
```

**Watch for.**
- `BlendPreset::AlphaBlend` is for straight (not premultiplied) alpha, which
  is what this atlas holds; it writes the premultiplied result the canvas
  convention asks for. A premultiplied source (a render target's texels) takes
  the `Premultiplied*` presets.
- `draw_rotated` turns CLOCKWISE (y points down) about `origin`, given in
  texels from the region's top-left corner.
- `begin` takes the pass to read its target, and `end` takes the same pass
  again to record into it. A drawing call outside begin/end is ignored and
  reported by the next `end()` as an error.
- `ratio` here is `frame.info.surface_ratio()`, surface pixels per CSS pixel:
  the batch's transform maps the CSS pixels the items are placed in onto the
  surface, and stays right on a canvas larger than the device's largest
  texture, where `pixel_ratio` would overstate the surface.

**See also.** AGENT-README.txt, "SPRITES AND SHAPES".

### Make a texture atlas in code with anti-aliased edges that mipmap cleanly

**When you want this.** Small procedural images (icons, discs, stars) packed
into one texture so a sprite batch draws them all in one run.

**The shape.** One RGBA buffer holds the cells side by side. Each texel's
alpha is the share of a grid of sub-samples inside the shape (anti-aliased
edges); its colour is the shade at its centre even where it is transparent,
so the CPU mip chain's box filter blends no black into the edges. The cells
are white and grey, so the sprite tint gives them their colour. A helper
returns each cell's source rectangle.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
/// The side of one atlas cell, in texels. The largest drawing of a cell is the arrow at the top of
/// its breathing: 1.4 x 1.35 x 96 = 181.4 CSS pixels, 363 device pixels on a canvas of pixel ratio
/// 2; 512 texels per cell is the first power of two at least that large, so that no cell is ever
/// magnified there.
pub const CELL: u32 = 512;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
            let i = ((y * width + x) * 4) as usize;
            let v = (shade.clamp(0.0, 1.0) * 255.0) as u8;
            pixels[i..i + 4].copy_from_slice(&[v, v, v, (coverage * 255.0).round() as u8]);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
/// The source rectangle of atlas cell `index`.
fn cell(index: usize) -> RectangleF {
    RectangleF::new((index as u32 * CELL) as f32, 0.0, CELL as f32, CELL as f32)
}
```

**Watch for.** Size a cell so it is never magnified at its largest drawing on
a high-density screen; the comment above shows the arithmetic.

### Switch a sprite batch between linear and nearest filtering

**When you want this.** Pixel art or a debugging view wants crisp texels;
smooth art wants linear filtering; the visitor switches at run time.

**The shape.** A page signal is handed to the layer; each frame the layer
reads it with `peek()` and calls `set_use_nearest_filtering` before drawing.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprite_scene.rs
            button { id: "sprites-filter-toggle", class: "{button}", onclick: move |_| nearest.set(!nearest()), if nearest() { "Use linear filtering" } else { "Use nearest filtering" } }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/sprites.rs
        let nearest = *self.nearest.peek();
```

The batch's draw-call and quad counts from its last `end` make a useful
read-out (`last_draw_call_count()`, `last_quad_count()`, shown in "Draw
sprites and shapes with a SpriteBatch in CSS pixels").

### Play animated textures: a texture array, or frames streamed through a ring

**When you want this.** Flip-book sprites - an icon that animates, a flame, a
loading wheel - drawn by the sprite batch on the clock's time.

**The shape.** `create_animated_texture(w, h, &frames, &AnimatedTextureOptions)`
takes RGBA frames. Default storage is a texture array (with optional GPU
mipmaps); `AnimatedTextureStorage::Streaming` uploads frames through a ring of
layers. `loop_mode` (here `PingPong`) and `frame_durations` set the timing.
The batch draws one with `draw_animated(&texture, time, destination, tint)`;
`get_frame_index(time)` says which frame shows.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
    // The animated textures: the same frames, stored two ways.
    let frames = animation_frames();
    let frame_slices: Vec<&[u8]> = frames.iter().map(Vec::as_slice).collect();
    let animated = graphics.create_animated_texture(FRAME_SIZE, FRAME_SIZE, &frame_slices, &AnimatedTextureOptions { mipmaps: true, frame_durations: vec![0.1], label: Some("more wedge".to_string()), ..AnimatedTextureOptions::default() })?;
    let streaming = graphics.create_animated_texture(
        FRAME_SIZE,
        FRAME_SIZE,
        &frame_slices,
        &AnimatedTextureOptions { loop_mode: AnimationLoopMode::PingPong, storage: Some(AnimatedTextureStorage::Streaming), frame_durations: vec![0.08], label: Some("more wedge (streaming)".to_string()), ..AnimatedTextureOptions::default() },
    )?;
    let sprites = graphics.create_sprite_batch()?;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
                    gpu.sprites.begin(&pass, SpriteBatchBeginOptions { transform: Affine2::from_scale(Vec2::splat(ratio)), ..SpriteBatchBeginOptions::default() })?;
                    gpu.sprites.draw_animated(&gpu.animated, time, RectangleF::new(css_width - 112.0, 16.0, 96.0, 96.0), Color4::WHITE);
                    gpu.sprites.draw_animated(&gpu.streaming, time, RectangleF::new(css_width - 224.0, 16.0, 96.0, 96.0), Color4::WHITE);
                    gpu.sprites.end(&mut pass)?;
```

**Watch for.** The sprite batch may share the 3D render pass (here, after the
skybox), so 2D overlays need no pass of their own.

### Draw a procedural texture once on the GPU and mipmap it

**When you want this.** A detailed picture made by a shader (a mosaic, a
noise pattern, a pattern too slow for the CPU) that never changes: draw it
once into a texture and sample it like any image.

**The shape.** Make a texture with `RENDER_ATTACHMENT` usage and a full mip
chain; build a pipeline from a WGSL shader with a full-screen triangle; make a
`RenderTargetView` of mip level 0; record one pass with `graphics.begin_frame()`
(not a canvas frame), draw 3 vertices, `submit()`; then
`generate_mipmaps(&texture)` on the GPU.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
/// Draws the mosaic (pool_mosaic.wgsl) once into a mipmapped sRGB texture.
fn mosaic_texture(graphics: &GraphicsContext) -> Result<GpuTexture, GraphicsException> {
    let (width, height) = FLOOR_TEXTURE;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
    let texture = graphics.create_texture_2d(width, height, format, usage, Texture2DOptions { mip_level_count: GpuTexture::full_mip_chain_length(width, height), label: Some("pool mosaic".to_string()) })?;
    let shader = graphics.create_shader(include_str!("pool_mosaic.wgsl"), Some("pool mosaic"));
    let pipeline = graphics.create_render_pipeline(&shader).with_color_target(format, ColorTargetOptions::default()).with_label("pool mosaic").build()?;
    let level = texture.handle().create_view(&wgpu::TextureViewDescriptor { base_mip_level: 0, mip_level_count: Some(1), ..wgpu::TextureViewDescriptor::default() });
    let target = RenderTargetView::new(level, format, width, height, None);
    let mut frame = graphics.begin_frame();
    {
        let mut pass = frame.begin_render_pass_to(&target, Some(Color4::BLACK), None)?;
        pass.set_pipeline(&pipeline);
        pass.draw(3, DrawOptions::default());
    }
    frame.submit()?;
    graphics.generate_mipmaps(&texture)?;
    Ok(texture)
}
```

The shader's header keeps its constants in step with the Rust side:

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/pool_mosaic.wgsl
// The texture's size in texels and the floor's shape (width / height): kept in step with
// FLOOR_TEXTURE and POOL_SIZE in water_pond.rs.
const RESOLUTION = vec2<f32>(2800.0, 1600.0);
const POOL_ASPECT = 1.75;
```

A sampler with a linear mip filter and anisotropy keeps the texture sharp at
grazing angles:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        let sampler = graphics.create_sampler(&SamplerDescription { mipmap_filter: wgpu::MipmapFilterMode::Linear, max_anisotropy: 8, ..SamplerDescription::linear_clamp() });
```

**Watch for.** Writing to an `Rgba8UnormSrgb` target stores colours the way
the shader computed them for display; the texture decodes them back to linear
when sampled.

## Text on the GPU

### Fetch fonts from the backend as bytes and read them for GPU text

**When you want this.** Text drawn on the canvas needs fonts. The WebGpu
text facility never uses a system font and has no fallback font, so the
application brings its fonts as bytes - here from the backend through the
generated client.

**The shape.** An async loader fetches each font file through the generated
`fonts::font_file_bytes` call (a file the backend serves), keeps the bytes in
the page cache, and reads them with `Font::from_bytes`. The scene spawns the
loader once from `use_hook` and puts the fonts into a signal the text layer
reads; the layer draws nothing until they arrive.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_scene.rs
/// Fetches the scene's two fonts from the backend (kept by the page cache) and reads them.
async fn load_fonts() -> Result<TextFonts, String> {
    let mut read = Vec::new();
    for (file, family) in [("roboto-regular.ttf", "Roboto"), ("opensans-regular.ttf", "Open Sans")] {
        let bytes = page_cache::bytes(&format!("font:{file}"), async move { fonts::font_file_bytes(file).await.map_err(|e| e.message().to_string()) })
            .await
            .map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {e}"))?;
        read.push(Font::from_bytes(bytes.as_ref().clone()).map_err(|e| format!("The font {family} ({file}): {e}"))?);
    }
    let open_sans = read.pop().ok_or("no font")?;
    let roboto = read.pop().ok_or("no font")?;
    Ok(TextFonts { roboto, open_sans })
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_scene.rs
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(TextRenderer::new(graphics.clone(), text_fonts, view, errors))));
    use_hook(move || {
        spawn(async move {
            match load_fonts().await {
                Ok(loaded) => text_fonts.set(Some(loaded)),
                Err(error) => load_error.set(Some(error)),
            }
        });
    });
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let Some(fonts) = self.fonts.peek().clone() else { return };
```

**Watch for.**
- A character the font lacks is drawn as that font's own `.notdef` glyph (a
  box in Roboto, nothing in Open Sans) and REPORTED in `missing`; it is never
  looked up in another font. Show what was reported:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_scene.rs
/// The characters a font reported missing, for the read-out.
fn missing_text(missing: &[MissingCharacter]) -> String {
    if missing.is_empty() {
        return "none".to_string();
    }
    missing.iter().map(|m| format!("U+{:04X} at byte {}", m.character as u32, m.text_index)).collect::<Vec<_>>().join(", ")
}
```

- `Font` is a shared handle; `font.id()` is unique in the program and keys
  caches (the layer re-lays-out when the pixel ratio or the font changes).

**See also.** AGENT-README.txt, "TEXT: FONTS FROM BYTES, NEVER FROM THE
SYSTEM" (codebrix-webgpu text facility).

### Lay text out once into a glyph atlas and draw it crisp through a sprite batch

**When you want this.** Game-style text on a GPU canvas: labels, scores,
captions, drawn with the rest of the 2D sprites, sharp at any pixel ratio.

**The shape.** A `GlyphAtlas` (codebrix-webgpu's text facility) shapes each
string, rasterises and packs its glyphs the first time they are needed, and
returns `TextQuads`. The layer lays out once per (pixel ratio, font) at the
size in DEVICE pixels, uploads the atlas into a graphics texture (made again
when the atlas grows; otherwise only the dirty region is written), and draws
the quads 1:1 with a sprite batch in device pixels, each text's origin rounded
to a whole pixel.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
        let atlases = Atlases {
            // Small to start with, so that the page shows the atlas growing (and the texture made again).
            whole: GlyphAtlas::new(GlyphAtlasOptions { width: 256, height: 256, max_width: 4096, max_height: 4096, format: AtlasPixelFormat::Rgba8, ..GlyphAtlasOptions::default() }),
            subpixel: GlyphAtlas::new(GlyphAtlasOptions { width: 256, height: 256, subpixel_positions: 4, ..GlyphAtlasOptions::default() }),
            whole_texture: None,
            subpixel_texture: None,
        };
```

Laying out is done once, and again only when the ratio or font changes:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
        let ratio = frame.info.pixel_ratio;
        let time = frame.info.time as f32;
        let (width, height) = (frame.info.width as f32, frame.info.height as f32);
        let key = (ratio, fonts.roboto.id());
        if self.laid_out_for != Some(key) {
            match self.lay_out(&fonts, ratio as f32) {
                Ok(()) => self.laid_out_for = Some(key),
                Err(error) => {
                    self.report(error);
                    return;
                }
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
        let mut add = |atlas: &mut GlyphAtlas, font: &Font, text: &str, size: f32, options: &ShapingOptions, at: (f32, f32, f32), look: Look, subpixel: bool| -> Result<(), String> {
            let quads = atlas.layout_text(font, text, size * ratio, options).map_err(|e| e.to_string())?;
            placed.push(Placed { quads, font: font.id(), subpixel, x_share: at.0, x: at.1, y: at.2, look, frame: None });
            Ok(())
        };
```

The upload keeps one texture in step with the atlas:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
    /// Brings an atlas's texture in step with the atlas: made (again) when there is none or the
    /// atlas has grown, otherwise only the changed region written.
    fn upload(graphics: &GraphicsContext, batch: &mut SpriteBatch, atlas: &mut GlyphAtlas, texture: &mut Option<GpuTexture>, made: &mut u32, uploads: &mut u32) -> Result<(), String> {
        let stale = texture.as_ref().is_none_or(|t| (t.width(), t.height()) != atlas.size());
        if stale {
            if let Some(old) = texture.take() {
                batch.forget(&old);
            }
            atlas.take_dirty();
            let made_now = graphics
                .create_texture_from_rgba(atlas.width(), atlas.height(), atlas.pixels(), RgbaTextureOptions { mipmaps: false, srgb: false, label: Some("glyph atlas".to_string()) })
                .map_err(|e| e.to_string())?;
            *texture = Some(made_now);
            *made += 1;
        } else if let Some(texture) = texture.as_ref() {
            if atlas.upload_to(graphics.queue(), texture.handle())? {
                *uploads += 1;
            }
        }
        Ok(())
    }
```

Drawing: an identity batch transform (device pixels), the origin on a whole
pixel, each quad drawn at its own size from its atlas rectangle:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
                    // Device pixels (identity transform): the quads are in device pixels already.
                    let options = SpriteBatchBeginOptions { blend: BlendPreset::AlphaBlend, ..SpriteBatchBeginOptions::default() };
                    if let Err(error) = batch.begin(&pass, options) {
                        failures.push(error.to_string());
                    }
                    let r = ratio as f32;
                    for item in &self.placed {
                        let texture = if item.subpixel { subpixel } else { whole };
                        // The origin on a whole device pixel: crisp glyphs.
                        let mut origin = Vec2::new((item.x_share * width + item.x * r).round(), (item.y * r).round());
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
/// The atlas rectangle of a quad as the batch takes it.
fn source(q: &codebrix_webgpu::text::GlyphQuad) -> RectangleF {
    RectangleF::new(q.source.x as f32, q.source.y as f32, q.source.width as f32, q.source.height as f32)
}
```

**Watch for.**
- Mipmaps OFF and `srgb: false` for the atlas texture (only level 0 is
  written; the texels are coverage, not colour); `AlphaBlend` with the
  `Rgba8` form (white, straight alpha).
- After a growth, `batch.forget(&old)` before the old texture is dropped.
- The atlas keeps each glyph once per (font, glyph, size, subpixel step):
  text that grows over time is laid out at one size and its quads scaled,
  not laid out at every size.
- This layer sizes text by `frame.info.pixel_ratio` (and keys its layout on
  it), as the text facility's units ask. That equals
  `frame.info.surface_ratio()` on every canvas within the device's largest
  texture; the sprite layers place their items with `surface_ratio()`.

**See also.** AGENT-README.txt, "THE GLYPH ATLAS: STRINGS AS QUADS" and "THE
UPLOAD" (it names this file as the worked example).

### Colour, centre, turn and scale laid-out text yourself

**When you want this.** The text facility shapes, rasterises and packs; where
the text goes, its colour, alignment, rotation and scale are the caller's.

**The shape.** The tint is the batch's tint (colour and alpha). A line is
centred by moving its origin by half the measured width. A turning line turns
each quad's offset about the text's origin and turns the quad by the same
angle. A doubled line scales the quads' positions and sizes (the glyphs are
then filtered, which is what scaling costs).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
                        if let Look::Centred(_) = item.look {
                            origin.x = (origin.x - item.quads.metrics.width / 2.0).round();
                        }
                        if let Some(frame) = item.frame {
                            batch.draw_rectangle(RectangleF::new(origin.x + frame.x - 4.0 * r, origin.y + frame.y - 4.0 * r, frame.width + 8.0 * r, frame.height + 8.0 * r), Color4::new(0.3, 0.35, 0.5, 1.0), 1.0);
                        }
                        for q in &item.quads.quads {
                            match item.look {
                                Look::Turning(_) => {
                                    // Each quad turned about the TEXT's origin (clockwise, y down).
                                    let angle = (time * 0.6).sin() * 0.5;
                                    let (s, c) = angle.sin_cos();
                                    let offset = Vec2::new(q.x * c - q.y * s, q.x * s + q.y * c);
                                    batch.draw_rotated(texture, origin + offset, source(q), tint, angle, Vec2::ZERO, Vec2::ONE);
                                }
                                Look::Doubled(_) => batch.draw_region(texture, RectangleF::new(origin.x + q.x * 2.0, origin.y + q.y * 2.0, q.width * 2.0, q.height * 2.0), source(q), tint),
                                _ => batch.draw_region(texture, RectangleF::new(origin.x + q.x, origin.y + q.y, q.width, q.height), source(q), tint),
                            }
                        }
```

Shaping options switch kerning off or add letter spacing (in pixels, so
multiplied by the ratio):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
        add(whole, &fonts.roboto, "Kerning on:  AVATAR Wave To.", 22.0, &plain, (column.0, column.1, line(32.0)), Look::Plain(ink), false)?;
        add(whole, &fonts.roboto, "Kerning off: AVATAR Wave To.", 22.0, &ShapingOptions { kerning: false, ..ShapingOptions::default() }, (column.0, column.1, line(32.0)), Look::Plain(soft), false)?;
        add(whole, &fonts.roboto, "Letter spacing 4 px", 22.0, &ShapingOptions { letter_spacing: 4.0 * ratio, ..ShapingOptions::default() }, (column.0, column.1, line(34.0)), Look::Plain(ink), false)?;
```

**Watch for.** Text is crisp only when its origin is on a whole pixel and it
is drawn at the size it was laid out at, unscaled and unrotated. For small
text, a second atlas with `subpixel_positions: 4` gives sharper spacing at
the cost of more atlas entries; vertical positions are never subpixel.

### Wrap a paragraph in a box, aligned left, right or centred

**When you want this.** A block of text must wrap to a width on the canvas -
a tooltip, a dialogue box, a caption - measured with the font's real shaping.

**The shape.** `layout_paragraph(font, text, size, &ParagraphOptions)` breaks
lines at spaces (and `\n`) so none is wider than `width`, and aligns each line;
`atlas.paragraph_quads(font, &paragraph)` turns it into quads like a single
line. The paragraph's origin is its first baseline; the box's top is `ascent`
above it.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_layer.rs
        // THE PARAGRAPHS: one text wrapped in a box three times, left, right and centred, below the
        // ladder. The paragraph's origin is its first baseline: the box's top is `ascent` above it.
        let top = baseline + 8.0;
        for (index, align) in [TextAlign::Left, TextAlign::Right, TextAlign::Center].into_iter().enumerate() {
            let options = ParagraphOptions { width: PARAGRAPH_WIDTH * ratio, align, ..ParagraphOptions::default() };
            let paragraph = layout_paragraph(&fonts.roboto, PARAGRAPH_TEXT, 14.0 * ratio, &options);
            let quads = whole.paragraph_quads(&fonts.roboto, &paragraph).map_err(|e| e.to_string())?;
            let frame = RectangleF::new(0.0, -paragraph.ascent, paragraph.box_width, paragraph.height);
            let x = 24.0 + index as f32 * (PARAGRAPH_WIDTH + 14.0);
            placed.push(Placed { quads, font: fonts.roboto.id(), subpixel: false, x_share: 0.0, x, y: top + paragraph.ascent / ratio, look: Look::Plain(ink), frame: Some(frame) });
        }
```

**Watch for.** `TextAlign` is `#[non_exhaustive]`: a `match` on it needs a `_`
arm. `ParagraphOptions` also has `max_lines`, `max_height` and
`break_anywhere` (for scripts written without spaces).

**See also.** AGENT-README.txt, "PARAGRAPHS: TEXT WRAPPED IN A BOX, ALIGNED,
LIMITED, SHRUNK TO FIT".

## Render bundles, compute and GPU timing

### Record a ring of objects once into a render bundle and replay it every frame

**When you want this.** Static draws whose commands never change - only the
uniforms they read - can be recorded once and replayed cheaply.

**The shape.** Build the pipeline (here a custom WGSL shader with
`MeshVertex` input from `MeshShapes::cube`, depth and back-face culling),
then `create_render_bundle_for_pipeline`, record `set_pipeline`,
`set_bind_group`, buffers and an instanced `draw_indexed`, and `finish`. Each
frame `pass.execute_bundle(&bundle)`; the shader reads the camera from the
uniform buffer, so the replay follows the camera.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
    // The ring of cubes, recorded once into a bundle.
    let cube = MeshShapes::cube(1.0, None);
    let cube_vertices = graphics.create_vertex_buffer(&cube.vertices, Some("more cube vertices"))?;
    let cube_indices = graphics.create_index_buffer_u32(&cube.indices, Some("more cube indices"))?;
    let cubes_shader = graphics.create_shader(include_str!("more_cubes.wgsl"), Some("more cubes"));
    let cubes_layout = graphics.create_bind_group_layout(Some("more cubes"), &[BindingLayoutEntry::uniform(0, wgpu::ShaderStages::VERTEX)]);
    let cubes_group = graphics.create_bind_group(&cubes_layout, Some("more cubes"), &[BindingEntry::for_buffer(0, &globals)]);
    let cubes_pipeline = graphics
        .create_render_pipeline(&cubes_shader)
        .with_vertex_buffer_of::<MeshVertex>(VertexLayoutOptions::default())
        .with_color_target(format, ColorTargetOptions::blended(BlendPreset::Opaque))
        .with_depth(DEPTH_FORMAT, DepthOptions::default())
        .with_culling(CullPreset::Back, wgpu::FrontFace::Ccw)
        .with_bind_group_layouts(&[&cubes_layout])
        .with_label("more cubes")
        .build()?;
    let mut recorder = graphics.create_render_bundle_for_pipeline(&cubes_pipeline, Some("cube ring"));
    recorder.set_pipeline(&cubes_pipeline)?;
    recorder.set_bind_group(0, &cubes_group);
    recorder.set_vertex_buffer(0, &cube_vertices, BufferRange::default());
    recorder.set_index_buffer(&cube_indices, wgpu::IndexFormat::Uint32, BufferRange::default());
    recorder.draw_indexed(cube.indices.len() as u32, DrawIndexedOptions { instance_count: 12, ..DrawIndexedOptions::default() });
    let bundle = recorder.finish(None);
```

The shader places each instance by its index:

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_cubes.wgsl
@vertex
fn vs_main(input: VertexInput, @builtin(instance_index) instance: u32) -> VertexOutput {
    let angle = f32(instance) / CUBES * 6.2831853;
    let center = vec3<f32>(cos(angle) * RING_RADIUS, 0.45, sin(angle) * RING_RADIUS);
    let world = input.position * 0.7 + center;
    let light = 0.3 + 0.7 * max(dot(input.normal, normalize(vec3<f32>(0.4, 1.0, 0.3))), 0.0);
    var output: VertexOutput;
    output.clip = globals.view_proj * vec4<f32>(world, 1.0);
    output.color = pow(hue(f32(instance) / CUBES) * 0.85 + 0.1, vec3<f32>(2.2)) * light;
    return output;
}
```

**Watch for.** A bundle is tied to the target formats, depth format and
sample count of the pipeline it was made for; a target of another kind needs
another bundle. `pow(c, 2.2)` turns a hand-picked sRGB-ish colour into linear
light before output.

### Move particles in a compute pass and let it decide the indirect draw's count

**When you want this.** A GPU simulation (particles, a crowd) is updated by a
compute shader, and how many instances are drawn should be decided on the GPU
without a readback.

**The shape.** A storage buffer holds the particles; an indirect buffer made
with `create_indirect_buffer_from(&[DrawIndirectArgs::new(6)])` holds the draw
arguments. The compute shader writes both (thread 0 writes the arguments).
Each frame: a compute pass dispatches over the particles, then the render pass
calls `draw_indirect(&indirect, 0)` with a pipeline that reads the particles
from storage and makes camera-facing discs.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
    // The particles: a storage buffer the compute pass writes, the indirect arguments it writes,
    // and the render pipeline that draws them.
    let particles = graphics.create_storage_buffer(PARTICLES as u64 * 32, Some("more particles"))?;
    let indirect = Rc::new(graphics.create_indirect_buffer_from(&[DrawIndirectArgs::new(6)], Some("more particle draw"))?);
    let compute_shader = graphics.create_shader(include_str!("more_compute.wgsl"), Some("more compute"));
    let compute_layout = graphics.create_bind_group_layout(
        Some("more compute"),
        &[BindingLayoutEntry::uniform(0, wgpu::ShaderStages::COMPUTE), BindingLayoutEntry::storage(1, wgpu::ShaderStages::COMPUTE, false), BindingLayoutEntry::storage(2, wgpu::ShaderStages::COMPUTE, false)],
    );
    let compute_group = graphics.create_bind_group(&compute_layout, Some("more compute"), &[BindingEntry::for_buffer(0, &globals), BindingEntry::for_buffer(1, &particles), BindingEntry::for_buffer(2, &indirect)]);
    let compute = graphics.create_compute_pipeline(&compute_shader).with_bind_group_layouts(&[&compute_layout]).with_label("more compute").build()?;
    let particles_shader = graphics.create_shader(include_str!("more_particles.wgsl"), Some("more particles"));
    let particles_layout = graphics.create_bind_group_layout(Some("more particles"), &[BindingLayoutEntry::uniform(0, wgpu::ShaderStages::VERTEX), BindingLayoutEntry::storage(1, wgpu::ShaderStages::VERTEX, true)]);
    let particles_group = graphics.create_bind_group(&particles_layout, Some("more particles"), &[BindingEntry::for_buffer(0, &globals), BindingEntry::for_buffer(1, &particles)]);
    let particles_pipeline = graphics
        .create_render_pipeline(&particles_shader)
        .with_color_target(format, ColorTargetOptions::blended(BlendPreset::Opaque))
        .with_depth(DEPTH_FORMAT, DepthOptions::default())
        .with_bind_group_layouts(&[&particles_layout])
        .with_label("more particles")
        .build()?;
```

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_compute.wgsl
@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var<storage, read_write> particles: array<Particle>;
@group(0) @binding(2) var<storage, read_write> draw_args: array<u32, 4>;

fn hue(t: f32) -> vec3<f32> {
    return clamp(abs(fract(vec3<f32>(t, t + 0.6667, t + 0.3333)) * 6.0 - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let count = arrayLength(&particles);
    let time = globals.time.x;
    if (id.x == 0u) {
        let visible = u32(f32(count) * (0.55 + 0.45 * sin(time * 0.7)));
        draw_args[0] = 6u;
        draw_args[1] = max(visible, 1u);
        draw_args[2] = 0u;
        draw_args[3] = 0u;
    }
    if (id.x >= count) {
        return;
    }
```

```wgsl
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_particles.wgsl
@vertex
fn vs_main(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> VertexOutput {
    var corners = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
    let particle = particles[instance];
    let corner = corners[vertex];
    let world = particle.position.xyz + (globals.camera_right.xyz * corner.x + globals.camera_up.xyz * corner.y) * particle.position.w;
    var output: VertexOutput;
    output.clip = globals.view_proj * vec4<f32>(world, 1.0);
    output.corner = corner;
    output.color = particle.color.rgb;
    return output;
}
```

The frame records the compute pass first, then the render pass that reads what
it wrote:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
                let mut graphics_frame = graphics.begin_canvas_frame(frame, Some(depth));
                {
                    // The compute pass first: what it writes, the render pass reads.
                    let timestamps = gpu.timer.as_ref().map(|timer| timer.pass(1)).transpose()?;
                    let mut pass = graphics_frame.begin_compute_pass(&ComputePassOptions { label: Some("more particles".to_string()), timestamps });
                    pass.set_pipeline(&gpu.compute);
                    pass.set_bind_group(0, &gpu.compute_group);
                    pass.dispatch(PARTICLES.div_ceil(64), 1, 1);
                }
                {
                    let timestamps = gpu.timer.as_ref().map(|timer| timer.pass(0)).transpose()?;
                    let options = RenderPassOptions { label: Some("more scene".to_string()), timestamps, ..RenderPassOptions::default() };
                    let mut pass = graphics_frame.begin_render_pass_with_options(None, None, Some(1.0), &options)?;
                    pass.execute_bundle(&gpu.bundle);
                    pass.set_pipeline(&gpu.particles_pipeline);
                    pass.set_bind_group(0, &gpu.particles_group);
                    pass.draw_indirect(&gpu.indirect, 0)?;
```

**Watch for.**
- The simulation is a function of `globals.time` (the clock's time), so
  pausing the clock freezes it and a seek lands exactly.
- `BindingLayoutEntry::storage(binding, stages, read_only)`: the render side
  binds the particles read-only, the compute side read-write.
- Dispatch `count.div_ceil(workgroup_size)` groups and return early in the
  shader for ids past the end.

### Read GPU results back periodically from a task the layer hands its buffers to

**When you want this.** The page shows values that live in GPU buffers (a
count a compute pass wrote, timer results), read asynchronously a few times a
second while the layer keeps drawing.

**The shape.** The page owns an `Rc<RefCell<Option<...>>>` slot and gives it
to the layer; `prepare` puts clones of the cheap handles (an `Rc` of the
buffer, the timer) in it. A task spawned from `use_hook` loops: sleep, take the
handles if present, await the reads, set a signal. The task ends with the
component.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
/// What the page reads back (twice a second): the layer hands these out once it has made them.
#[derive(Clone)]
pub struct MoreReadback {
    /// The indirect arguments the compute pass writes.
    pub indirect: Rc<GpuBuffer>,
    /// The GPU timer (slot 0 the render pass, slot 1 the compute pass), where timestamps exist.
    pub timer: Option<GpuTimer>,
}

/// Where the layer puts its [`MoreReadback`] for the page.
pub type ReadbackSlot = Rc<RefCell<Option<MoreReadback>>>;
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
    fn prepare(&mut self, _context: &GpuContext, target: &CanvasTarget) {
        match create_gpu(&self.graphics, target.format) {
            Ok(gpu) => {
                *self.readback.borrow_mut() = Some(MoreReadback { indirect: gpu.indirect.clone(), timer: gpu.timer.clone() });
                self.gpu = Some(gpu);
            }
            Err(error) => self.report(error.to_string()),
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_scene.rs
    {
        // Twice a second: the query results and the indirect arguments, read asynchronously. The
        // task ends with the scene.
        let readback = readback.clone();
        use_hook(move || {
            spawn(async move {
                loop {
                    sleep_ms(500).await;
                    let Some(handles) = readback.borrow().clone() else { continue };
                    let mut next = queries.peek().clone();
                    next.failure = None;
                    match handles.indirect.read::<u32>(Some(4), 0).await {
                        Ok(arguments) => next.particles_drawn = arguments.get(1).copied(),
                        Err(error) => next.failure = Some(error.to_string()),
                    }
                    if let Some(timer) = handles.timer.as_ref() {
                        match timer.read_milliseconds().await {
                            Ok(Some(ms)) if ms.len() >= 2 => next.gpu_ms = Some([ms[0], ms[1]]),
                            Ok(_) => {}
                            Err(error) => next.failure = Some(error.to_string()),
                        }
                    }
                    next.reads += 1;
                    queries.set(next);
                }
            });
        });
    }
```

**Watch for.** Clone the handle out of the `RefCell` before awaiting
(`readback.borrow().clone()`), so no borrow is held across an `.await`.

### Time GPU passes with timestamp queries where the browser grants them

**When you want this.** Measure how long a render or compute pass takes on
the GPU - where the adapter supports `timestamp-query`, without breaking where
it does not.

**The shape.** The page asks for the feature as optional (see "Ask for the
page's one WebGPU device with an optional feature" in
BLUEPRINTS-GpuSetupAndSurfaces.md). The layer makes a `GpuTimer` with one slot per pass only when
`graphics.has_feature(TIMESTAMP_QUERY)`, hands `timer.pass(slot)` to each
pass's options, and calls `timer.resolve(&mut graphics_frame)` after the
passes. The page reads `timer.read_milliseconds().await` on its own schedule.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
    // The GPU timer where the browser granted timestamps.
    let timer = if graphics.has_feature(wgpu::Features::TIMESTAMP_QUERY) { Some(graphics.create_timer(2, Some("more timer"))?) } else { None };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_layer.rs
                if let Some(timer) = gpu.timer.as_ref() {
                    timer.resolve(&mut graphics_frame);
                }
```

The page says plainly when there is nothing to measure:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_scene.rs
    let gpu_time = match (q.timestamps, q.gpu_ms) {
        (false, _) => "not measured: this browser did not grant timestamp-query".to_string(),
        (true, Some([render, compute])) => format!("render pass {render:.3} ms, compute pass {compute:.3} ms"),
        (true, None) => "waiting".to_string(),
    };
```

**See also.** "Measure CPU and GPU frame timings with the FrameTimer" in
BLUEPRINTS-ScenesAndModels.md: the feature demos' frame timer, which needs no
browser feature.

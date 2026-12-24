# CodeBrix.WebPlatform.WebGpu Blueprints

These blueprints are a set of how-tos for putting WebGPU graphics, 3D scenes
and 2D animation into a CodeBrix.WebPlatform application with the WebGpu
add-ins, drawn from GraphicsDemo, the sample application in this repository.
GraphicsDemo has one backend and two frontend applications: a graphics
frontend of 3D scenes and feature demos, and an animation frontend that plays
a catalogue of animation scenes on one clock. Each blueprint says when you
want it, gives the code, and names the files it came from, so you can open the
real thing and read the rest of it. Nothing here is invented: every code block
comes from a file of GraphicsDemo or, in the few places where another sample
of the family shows a subject more fully, from that sample, named with its
repository. The blueprints are grouped into files by topic, and this index is
where to start: pick the file that covers what you are building, or go to the
full recipe list below and jump straight to the one you need.

The blueprints are written in the shape the CodeBrix.WebPlatform family
teaches: a C#/.NET backend on ASP.NET Core; Rust frontends compiled to
WebAssembly that reach the browser through web-sys, with as little JavaScript
as possible and none of the application's own; and a .NET build program that
generates the frontends' client code, materializes the crates and builds,
serves and runs the site, with no Node.js anywhere. The WebGpu add-ins are
crate bundles the build program registers: CodeBrix.WebPlatform.WebGpu brings
the `codebrix-webgpu` crate (the WebGPU device, one canvas host with its
layers, input and clock, PNG and JPEG decoding, and GPU text);
CodeBrix.WebPlatform.WebGpu.Graphics brings `codebrix-webgpu-graphics` (meshes,
models, lights, shadows, effects and water, drawn as a layer of that canvas);
and CodeBrix.WebPlatform.WebGpu.Animation brings `codebrix-webgpu-animation`
(drawing sessions of shapes, text, pictures, effects, painting and water,
bound to the time) together with the backend's picture-pixels writer. The two
drawing crates never name each other: only the application puts their layers
on one canvas. The backend serves every model, panorama, font, picture and
document the frontends draw, so the frontends read nothing else.

A code block introduced by a `// From` comment (`# From` or `<!-- From -->` in
files with another comment form) is verbatim from the file it names. A block
introduced by `// Adapted from` was trimmed or recast, and the file it names is
the original. Packages are referred to by library or add-in name rather than
by package identifier or version. The application's own project file is the
source of truth for the exact package it references.

The framework-level subjects - the backend contract and the generated client,
routing, state, styling, code splitting, testing and deployment in general -
are the subject of the CodeBrix.WebPlatform repository's blueprints; the files
here show them only as far as GraphicsDemo uses them.

## The blueprint files

**The application and the canvas**

- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - The application around the GPU code: the solution layout, each frontend's Cargo.toml and Dioxus.toml, the build program and the registration of the WebGpu crate bundles, the page shell, scene controls, legends and read-outs as data, signals fed from the render loop, deep links, the backend's security headers, ETags and compression, two frontend applications behind one backend, and the tests - asset libraries, model files, CPU twins of GPU work and pixel checks run from the page.
- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - Getting a WebGPU device and the canvas host on the page: the standard and the page's own message where WebGPU is missing, an optional animation, the adapter, sizing, several layers on one canvas and one clock, adding and removing layers, switching scenes, a second canvas, seeking and speed, named points, and GPU errors collected and shown on the page.
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - Drawing with the device yourself: layers written with raw wgpu and WGSL, shared uniform blocks, compiling every built-in shader, readback and error scopes, pointer, wheel, keys and pointer lock, textured quads, sprite batches and texture atlases, animated and procedural textures, GPU text through a glyph atlas and wrapped paragraphs, render bundles, compute with indirect draws, and GPU timestamps.

**3D graphics**

- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - The graphics crate's scenes: lit built-in shapes and instancing, your own meshes, depth buffers, a 3D layer over a 2D one or over the page, orbit, orthographic and timed cameras, an overview inset, glTF models built and placed from a scene description, sizing and levels of detail, culling, animation clips, skinning and morphs on the clock, actors on paths, picking with rays and page labels that follow objects, frame timings, and a 3D scene rendered into a texture the animation crate reads.
- [BLUEPRINTS-LightingAndEffects.md](BLUEPRINTS-LightingAndEffects.md) - Lighting and effects for those scenes: the default environment, a procedural sky or an HDR panorama as image-based light and skybox, the HDR path and tone mapping, point lights and spotlights, sun and spotlight shadows, per-instance tint, fade and glow, bloom, two-pass translucency, multisampling, GPU particle systems, and water - a simulated pool stirred by the pointer and rain, and open-water waves with floating objects and a wake.
- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - How the files a scene draws get from the backend to the page: an assets library of embedded resources read once, [WireFile] actions for model files, fonts, pictures, captions, SVG and Lottie documents, models and scene descriptions built in code on the backend, pictures sent as pixels or as PNG and JPEG files, and the frontend side - fetching every resource once before the first scene and keeping it for the life of the page.

**2D animation**

- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - Where to start with the Animation crate: fonts from backend bytes, scenes that record into a VectorScene at a given time, shared headers and kits, still and moving layers, second sessions in part of the frame, a catalogue of scenes on one clock with keys, buttons, a scrubber, named points, pointer input, the debug overlay and the renderer's statistics, then easing, timelines, the playback controller, keyframe tracks, group fades and time windows.
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - What goes on the layers: colour ramps and gradient fills, paths drawn on, trimmed, dashed, travelled along, morphed, combined, outlined and inflated, shadows, glows and blurs, bloom, vignette and tone curves as GPU passes, layer transitions, GPU and CPU noise, seeded randomness, particles and motion blur.
- [BLUEPRINTS-Animation-TextAndCaptions.md](BLUEPRINTS-Animation-TextAndCaptions.md) - Text drawn by the Animation crate: aligning, tracking and measuring a line, variable font weights, kerning, paragraphs with guides, ellipsis and vertical centring, clean and outside outlines with gradient fills, typewriter, soft reveals and staggers, and captions burned in from an SRT file.
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - Cameras over the layers with parallax, zoom and roll, clipping and masking groups and layers, masks that move every frame, and safe-area guides for frames that will become video, with one scene description laid out for several frame shapes.
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - Pictures in an animation: the backend's picture-pixels form and PNG and JPEG files, pictures painted in code or per pixel on the CPU and coloured with a ramp, sharp pixel art, a picture's transform, opacity and tint on tracks, shapes rebuilt every frame, and sprite sheets played by time.
- [BLUEPRINTS-Animation-FormationsAndCombinedMotion.md](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md) - Motion built from paths and bindings: text drawn on by its outlines, set along a path or sent as a train of letters, a wheel rolled over hills, dots and leaves gathered into formations, combined bindings, transform anchors, questions asked of a path, bool tracks that switch layers, and a hidden matte layer.
- [BLUEPRINTS-Animation-WipesBlendsAndLooks.md](BLUEPRINTS-Animation-WipesBlendsAndLooks.md) - Whole renders and how they are drawn: sessions rebuilt from the frame's time and from page controls, an animation floating on the page through a transparent canvas, fixed-width strokes, hand-drawn lines that boil, line and flat looks, one session drawn over another with a blend mode, and wipes between two renders.
- [BLUEPRINTS-Animation-VectorSceneAndCoverageText.md](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md) - The low-level door: drawing straight on the VectorScene beside a session's shapes - strokes, dashes, linear, radial, two-point radial and sweep gradients, mix and compose groups and clips, image brushes - and crisp coverage text for small labels, laid-out text through the VectorScene, what shows for missing characters, and the renderer's statistics as read-outs.
- [BLUEPRINTS-Animation-SvgAndLottie.md](BLUEPRINTS-Animation-SvgAndLottie.md) - SVG documents and Lottie animations as session elements: parts animated by id, a document's own SMIL or CSS animation at the session's time, what a document does not draw, elements made afresh for each moment, Lottie loops, ping-pong, speed and marker spans, and the pictures a Lottie image layer names.
- [BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md) - Single brushstrokes painted on one after another, hard-edged masks, maps of which element owns each pixel coloured on the GPU and re-coloured cheaply every frame, a brushstroke mosaic, textures in a stroke's own axes, and costly pictures painted once a second and dissolved between.
- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - Painting a picture with thousands of strokes in one GPU draw: brush tips and source pictures made in code, grids and direction fields, a painting planned in stages on the clock, limited palettes and Oklab mixing, colours picked live from a moving source or a 3D scene, strokes anchored to moving parts, boil and flow, one painting turned into another, canvas weave and paint thickness, and large stills drawn from checkpoints.
- [BLUEPRINTS-Animation-WaterRipplesAndReflections.md](BLUEPRINTS-Animation-WaterRipplesAndReflections.md) - Water in the 2D crate: a layer seen through ripples that stay exact under seeking, stones dropped where the visitor clicks, things floating on the field's CPU twin, reflections below a waterline, painted water over one ripple field, and refraction through a simulated wave field stirred by the pointer.

**Beyond the sample**

- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - Lists the topics that GraphicsDemo does not demonstrate yet, so a reader looking for one of them knows the gap is known rather than hidden in another file.

## Every recipe

### ApplicationAndBuild

- [Lay out the solution with the build program and the tests in folders of their own](BLUEPRINTS-ApplicationAndBuild.md#lay-out-the-solution-with-the-build-program-and-the-tests-in-folders-of-their-own)
- [Name the WebGpu and Graphics crates in a frontend's Cargo.toml](BLUEPRINTS-ApplicationAndBuild.md#name-the-webgpu-and-graphics-crates-in-a-frontends-cargotoml)
- [Name the WebGpu and Animation crates in an animation frontend's Cargo.toml](BLUEPRINTS-ApplicationAndBuild.md#name-the-webgpu-and-animation-crates-in-an-animation-frontends-cargotoml)
- [Keep Dioxus.toml to the page title and let the build program give the base path](BLUEPRINTS-ApplicationAndBuild.md#keep-dioxustoml-to-the-page-title-and-let-the-build-program-give-the-base-path)
- [Know what the build writes into a frontend folder, including a vendor folder shared with another frontend](BLUEPRINTS-ApplicationAndBuild.md#know-what-the-build-writes-into-a-frontend-folder-including-a-vendor-folder-shared-with-another-frontend)
- [Give the WebAssembly release build a size-first profile](BLUEPRINTS-ApplicationAndBuild.md#give-the-webassembly-release-build-a-size-first-profile)
- [Write a build program with check, generate, build, run and serve commands](BLUEPRINTS-ApplicationAndBuild.md#write-a-build-program-with-check-generate-build-run-and-serve-commands)
- [Find the application's folder from the build program wherever it was built](BLUEPRINTS-ApplicationAndBuild.md#find-the-applications-folder-from-the-build-program-wherever-it-was-built)
- [Reference the host-tools package for the machine the build program runs on](BLUEPRINTS-ApplicationAndBuild.md#reference-the-host-tools-package-for-the-machine-the-build-program-runs-on)
- [Keep one version property per package family in every project file](BLUEPRINTS-ApplicationAndBuild.md#keep-one-version-property-per-package-family-in-every-project-file)
- [Register the WebGpu add-ins' crate bundles in the build program before materializing](BLUEPRINTS-ApplicationAndBuild.md#register-the-webgpu-add-ins-crate-bundles-in-the-build-program-before-materializing)
- [Report what each crate bundle added and what it shared](BLUEPRINTS-ApplicationAndBuild.md#report-what-each-crate-bundle-added-and-what-it-shared)
- [Write the site's notices files after every build](BLUEPRINTS-ApplicationAndBuild.md#write-the-sites-notices-files-after-every-build)
- [Set up the platform's clients on the first render](BLUEPRINTS-ApplicationAndBuild.md#set-up-the-platforms-clients-on-the-first-render)
- [Load the generated Tailwind stylesheet and an unhashed favicon from the root component](BLUEPRINTS-ApplicationAndBuild.md#load-the-generated-tailwind-stylesheet-and-an-unhashed-favicon-from-the-root-component)
- [Size and frame a canvas with classes the page passes in](BLUEPRINTS-ApplicationAndBuild.md#size-and-frame-a-canvas-with-classes-the-page-passes-in)
- [Lay an HTML legend over the canvas without stealing its input](BLUEPRINTS-ApplicationAndBuild.md#lay-an-html-legend-over-the-canvas-without-stealing-its-input)
- [Declare a scene's controls as data and render them from one component](BLUEPRINTS-ApplicationAndBuild.md#declare-a-scenes-controls-as-data-and-render-them-from-one-component)
- [Give a scene its own controls, legend and read-outs on the page](BLUEPRINTS-ApplicationAndBuild.md#give-a-scene-its-own-controls-legend-and-read-outs-on-the-page)
- [Mark the current item and keep it in view inside its own scroll box](BLUEPRINTS-ApplicationAndBuild.md#mark-the-current-item-and-keep-it-in-view-inside-its-own-scroll-box)
- [Feed the page a signal from the render loop](BLUEPRINTS-ApplicationAndBuild.md#feed-the-page-a-signal-from-the-render-loop)
- [Re-render markup that reads shared RefCell state by bumping a revision signal](BLUEPRINTS-ApplicationAndBuild.md#re-render-markup-that-reads-shared-refcell-state-by-bumping-a-revision-signal)
- [Hold resources fetched once at start-up where every scene can reach them](BLUEPRINTS-ApplicationAndBuild.md#hold-resources-fetched-once-at-start-up-where-every-scene-can-reach-them)
- [Choose between two pages of one frontend from the address, without a router](BLUEPRINTS-ApplicationAndBuild.md#choose-between-two-pages-of-one-frontend-from-the-address-without-a-router)
- [Start at a scene, a time and a paused clock from the address](BLUEPRINTS-ApplicationAndBuild.md#start-at-a-scene-a-time-and-a-paused-clock-from-the-address)
- [Keep the build's output out of wwwroot and switch off static web assets](BLUEPRINTS-ApplicationAndBuild.md#keep-the-builds-output-out-of-wwwroot-and-switch-off-static-web-assets)
- [Set the strict Content-Security-Policy a WebGPU site needs](BLUEPRINTS-ApplicationAndBuild.md#set-the-strict-content-security-policy-a-webgpu-site-needs)
- [Declare the request marker in a declarations file of its own](BLUEPRINTS-ApplicationAndBuild.md#declare-the-request-marker-in-a-declarations-file-of-its-own)
- [Answer an unknown asset name with the standard problem body that says what exists](BLUEPRINTS-ApplicationAndBuild.md#answer-an-unknown-asset-name-with-the-standard-problem-body-that-says-what-exists)
- [Give every served file a strong ETag and let caches revalidate it](BLUEPRINTS-ApplicationAndBuild.md#give-every-served-file-a-strong-etag-and-let-caches-revalidate-it)
- [Compress the backend's file answers when they are public assets](BLUEPRINTS-ApplicationAndBuild.md#compress-the-backends-file-answers-when-they-are-public-assets)
- [Record every third-party asset pack in a notices file of the application's own](BLUEPRINTS-ApplicationAndBuild.md#record-every-third-party-asset-pack-in-a-notices-file-of-the-applications-own)
- [Declare two named frontend applications that share one backend](BLUEPRINTS-ApplicationAndBuild.md#declare-two-named-frontend-applications-that-share-one-backend)
- [Put a page of your own at the site root when every application has a name](BLUEPRINTS-ApplicationAndBuild.md#put-a-page-of-your-own-at-the-site-root-when-every-application-has-a-name)
- [Build one frontend application of several and leave the others in place](BLUEPRINTS-ApplicationAndBuild.md#build-one-frontend-application-of-several-and-leave-the-others-in-place)
- [Work on one application of a split site](BLUEPRINTS-ApplicationAndBuild.md#work-on-one-application-of-a-split-site)
- [Decide where to cut: one application per kind of visitor and per set of add-in crates](BLUEPRINTS-ApplicationAndBuild.md#decide-where-to-cut-one-application-per-kind-of-visitor-and-per-set-of-add-in-crates)
- [Plan the site's addresses: a root application or a page of your own at /](BLUEPRINTS-ApplicationAndBuild.md#plan-the-sites-addresses-a-root-application-or-a-page-of-your-own-at-)
- [Share components of your own between applications through a path crate](BLUEPRINTS-ApplicationAndBuild.md#share-components-of-your-own-between-applications-through-a-path-crate)
- [Serve fonts and other shared files once, from the backend, for every application](BLUEPRINTS-ApplicationAndBuild.md#serve-fonts-and-other-shared-files-once-from-the-backend-for-every-application)
- [Decide where state that several applications need lives](BLUEPRINTS-ApplicationAndBuild.md#decide-where-state-that-several-applications-need-lives)
- [Link into another application and hand it what to open in the address](BLUEPRINTS-ApplicationAndBuild.md#link-into-another-application-and-hand-it-what-to-open-in-the-address)
- [Keep one look across applications without a shared stylesheet](BLUEPRINTS-ApplicationAndBuild.md#keep-one-look-across-applications-without-a-shared-stylesheet)
- [Cache each application on its own](BLUEPRINTS-ApplicationAndBuild.md#cache-each-application-on-its-own)
- [Decide which projects get tests, and keep the fast ones apart from the container ones](BLUEPRINTS-ApplicationAndBuild.md#decide-which-projects-get-tests-and-keep-the-fast-ones-apart-from-the-container-ones)
- [Gather every problem into a list and assert the list is empty](BLUEPRINTS-ApplicationAndBuild.md#gather-every-problem-into-a-list-and-assert-the-list-is-empty)
- [Test an asset library: what it serves, what it refuses, and that it reads once](BLUEPRINTS-ApplicationAndBuild.md#test-an-asset-library-what-it-serves-what-it-refuses-and-that-it-reads-once)
- [Prove a model file's external files and clips exist by reading its JSON chunk](BLUEPRINTS-ApplicationAndBuild.md#prove-a-model-files-external-files-and-clips-exist-by-reading-its-json-chunk)
- [Test a model built in code and that its blob is the same every time](BLUEPRINTS-ApplicationAndBuild.md#test-a-model-built-in-code-and-that-its-blob-is-the-same-every-time)
- [Pin the backend's scene layout to its placement formulas](BLUEPRINTS-ApplicationAndBuild.md#pin-the-backends-scene-layout-to-its-placement-formulas)
- [Check the graphics crate's async texture and buffer paths](BLUEPRINTS-ApplicationAndBuild.md#check-the-graphics-crates-async-texture-and-buffer-paths)
- [Check the GPU wave field against its CPU twin in the page](BLUEPRINTS-ApplicationAndBuild.md#check-the-gpu-wave-field-against-its-cpu-twin-in-the-page)
- [Work out the colour a pixel should show after tone mapping, on the CPU](BLUEPRINTS-ApplicationAndBuild.md#work-out-the-colour-a-pixel-should-show-after-tone-mapping-on-the-cpu)
- [Check a scene's pixels at sample points from the page](BLUEPRINTS-ApplicationAndBuild.md#check-a-scenes-pixels-at-sample-points-from-the-page)
- [Declare sample points that a pixel run-check reads for a scene](BLUEPRINTS-ApplicationAndBuild.md#declare-sample-points-that-a-pixel-run-check-reads-for-a-scene)
- [Give a scene a pixel check of its own](BLUEPRINTS-ApplicationAndBuild.md#give-a-scene-a-pixel-check-of-its-own)

### GpuSetupAndSurfaces

- [Ask for the page's one WebGPU device with an optional feature](BLUEPRINTS-GpuSetupAndSurfaces.md#ask-for-the-pages-one-webgpu-device-with-an-optional-feature)
- [Ask the browser for WebGPU once and show the standard message when it is missing](BLUEPRINTS-GpuSetupAndSurfaces.md#ask-the-browser-for-webgpu-once-and-show-the-standard-message-when-it-is-missing)
- [Show the page's own panel where the browser has no WebGPU](BLUEPRINTS-GpuSetupAndSurfaces.md#show-the-pages-own-panel-where-the-browser-has-no-webgpu)
- [Make a WebGPU animation optional with WebGpuBoundary and no fallback](BLUEPRINTS-GpuSetupAndSurfaces.md#make-a-webgpu-animation-optional-with-webgpuboundary-and-no-fallback)
- [Show what the adapter is](BLUEPRINTS-GpuSetupAndSurfaces.md#show-what-the-adapter-is)
- [Size the canvas host with classes and describe its keys in its label](BLUEPRINTS-GpuSetupAndSurfaces.md#size-the-canvas-host-with-classes-and-describe-its-keys-in-its-label)
- [Put two independent layers on one canvas with one clock](BLUEPRINTS-GpuSetupAndSurfaces.md#put-two-independent-layers-on-one-canvas-with-one-clock)
- [Stack source layers below and above the animation layer on one canvas](BLUEPRINTS-GpuSetupAndSurfaces.md#stack-source-layers-below-and-above-the-animation-layer-on-one-canvas)
- [Add and remove a layer while the canvas runs](BLUEPRINTS-GpuSetupAndSurfaces.md#add-and-remove-a-layer-while-the-canvas-runs)
- [Write a layer that draws nothing and only watches input and frames](BLUEPRINTS-GpuSetupAndSurfaces.md#write-a-layer-that-draws-nothing-and-only-watches-input-and-frames)
- [Switch between several GPU scenes with buttons and a query parameter](BLUEPRINTS-GpuSetupAndSurfaces.md#switch-between-several-gpu-scenes-with-buttons-and-a-query-parameter)
- [Leave a scene and get its graphics memory back](BLUEPRINTS-GpuSetupAndSurfaces.md#leave-a-scene-and-get-its-graphics-memory-back)
- [Reuse one scene component for two variants with a kind enum](BLUEPRINTS-GpuSetupAndSurfaces.md#reuse-one-scene-component-for-two-variants-with-a-kind-enum)
- [Show a second canvas of the same scene with some settings held](BLUEPRINTS-GpuSetupAndSurfaces.md#show-a-second-canvas-of-the-same-scene-with-some-settings-held)
- [Seek the clock and change its speed from buttons](BLUEPRINTS-GpuSetupAndSurfaces.md#seek-the-clock-and-change-its-speed-from-buttons)
- [React to a named point on the clock in every layer in the same frame](BLUEPRINTS-GpuSetupAndSurfaces.md#react-to-a-named-point-on-the-clock-in-every-layer-in-the-same-frame)
- [Report per-frame state from a layer to the page through signals](BLUEPRINTS-GpuSetupAndSurfaces.md#report-per-frame-state-from-a-layer-to-the-page-through-signals)
- [Collect GPU errors every frame and show them on the page](BLUEPRINTS-GpuSetupAndSurfaces.md#collect-gpu-errors-every-frame-and-show-them-on-the-page)
- [Wrap an AnimationLayer to count GPU errors and frames into signals](BLUEPRINTS-GpuSetupAndSurfaces.md#wrap-an-animationlayer-to-count-gpu-errors-and-frames-into-signals)
- [Show that two libraries on one device both see its errors](BLUEPRINTS-GpuSetupAndSurfaces.md#show-that-two-libraries-on-one-device-both-see-its-errors)

### DrawingAndShaders

- [Write a layer with raw wgpu: prepare once, draw every frame](BLUEPRINTS-DrawingAndShaders.md#write-a-layer-with-raw-wgpu-prepare-once-draw-every-frame)
- [Write WGSL that makes its vertices in the shader and packs a 16-byte uniform block](BLUEPRINTS-DrawingAndShaders.md#write-wgsl-that-makes-its-vertices-in-the-shader-and-packs-a-16-byte-uniform-block)
- [Blend a translucent layer over the layers below](BLUEPRINTS-DrawingAndShaders.md#blend-a-translucent-layer-over-the-layers-below)
- [Share one uniform block between your own WGSL shaders](BLUEPRINTS-DrawingAndShaders.md#share-one-uniform-block-between-your-own-wgsl-shaders)
- [Compile every built-in shader in this browser and list the compiler's messages](BLUEPRINTS-DrawingAndShaders.md#compile-every-built-in-shader-in-this-browser-and-list-the-compilers-messages)
- [Read a buffer back from the GPU, await a pipeline's verdict, and catch an error in a scope](BLUEPRINTS-DrawingAndShaders.md#read-a-buffer-back-from-the-gpu-await-a-pipelines-verdict-and-catch-an-error-in-a-scope)
- [Handle pointer, wheel and keys in a layer](BLUEPRINTS-DrawingAndShaders.md#handle-pointer-wheel-and-keys-in-a-layer)
- [Claim keys so the canvas keeps them from the page](BLUEPRINTS-DrawingAndShaders.md#claim-keys-so-the-canvas-keeps-them-from-the-page)
- [Lock the pointer to the canvas and read relative movement](BLUEPRINTS-DrawingAndShaders.md#lock-the-pointer-to-the-canvas-and-read-relative-movement)
- [Treat a cancelled pointer as no click](BLUEPRINTS-DrawingAndShaders.md#treat-a-cancelled-pointer-as-no-click)
- [Build a textured, indexed quad through the graphics library's resources](BLUEPRINTS-DrawingAndShaders.md#build-a-textured-indexed-quad-through-the-graphics-librarys-resources)
- [Draw sprites and shapes with a SpriteBatch in CSS pixels](BLUEPRINTS-DrawingAndShaders.md#draw-sprites-and-shapes-with-a-spritebatch-in-css-pixels)
- [Make a texture atlas in code with anti-aliased edges that mipmap cleanly](BLUEPRINTS-DrawingAndShaders.md#make-a-texture-atlas-in-code-with-anti-aliased-edges-that-mipmap-cleanly)
- [Switch a sprite batch between linear and nearest filtering](BLUEPRINTS-DrawingAndShaders.md#switch-a-sprite-batch-between-linear-and-nearest-filtering)
- [Play animated textures: a texture array, or frames streamed through a ring](BLUEPRINTS-DrawingAndShaders.md#play-animated-textures-a-texture-array-or-frames-streamed-through-a-ring)
- [Draw a procedural texture once on the GPU and mipmap it](BLUEPRINTS-DrawingAndShaders.md#draw-a-procedural-texture-once-on-the-gpu-and-mipmap-it)
- [Fetch fonts from the backend as bytes and read them for GPU text](BLUEPRINTS-DrawingAndShaders.md#fetch-fonts-from-the-backend-as-bytes-and-read-them-for-gpu-text)
- [Lay text out once into a glyph atlas and draw it crisp through a sprite batch](BLUEPRINTS-DrawingAndShaders.md#lay-text-out-once-into-a-glyph-atlas-and-draw-it-crisp-through-a-sprite-batch)
- [Colour, centre, turn and scale laid-out text yourself](BLUEPRINTS-DrawingAndShaders.md#colour-centre-turn-and-scale-laid-out-text-yourself)
- [Wrap a paragraph in a box, aligned left, right or centred](BLUEPRINTS-DrawingAndShaders.md#wrap-a-paragraph-in-a-box-aligned-left-right-or-centred)
- [Record a ring of objects once into a render bundle and replay it every frame](BLUEPRINTS-DrawingAndShaders.md#record-a-ring-of-objects-once-into-a-render-bundle-and-replay-it-every-frame)
- [Move particles in a compute pass and let it decide the indirect draw's count](BLUEPRINTS-DrawingAndShaders.md#move-particles-in-a-compute-pass-and-let-it-decide-the-indirect-draws-count)
- [Read GPU results back periodically from a task the layer hands its buffers to](BLUEPRINTS-DrawingAndShaders.md#read-gpu-results-back-periodically-from-a-task-the-layer-hands-its-buffers-to)
- [Time GPU passes with timestamp queries where the browser grants them](BLUEPRINTS-DrawingAndShaders.md#time-gpu-passes-with-timestamp-queries-where-the-browser-grants-them)

### ScenesAndModels

- [Share the canvas host's device with the graphics library](BLUEPRINTS-ScenesAndModels.md#share-the-canvas-hosts-device-with-the-graphics-library)
- [Draw lit built-in shapes with the MeshRenderer and materials](BLUEPRINTS-ScenesAndModels.md#draw-lit-built-in-shapes-with-the-meshrenderer-and-materials)
- [Draw many copies of one mesh in one instanced draw](BLUEPRINTS-ScenesAndModels.md#draw-many-copies-of-one-mesh-in-one-instanced-draw)
- [Build a mesh from your own vertices and draw it unlit](BLUEPRINTS-ScenesAndModels.md#build-a-mesh-from-your-own-vertices-and-draw-it-unlit)
- [Give a 3D layer its own depth buffer, sized on resize](BLUEPRINTS-ScenesAndModels.md#give-a-3d-layer-its-own-depth-buffer-sized-on-resize)
- [Draw a 3D scene straight into the canvas over a 2D layer below](BLUEPRINTS-ScenesAndModels.md#draw-a-3d-scene-straight-into-the-canvas-over-a-2d-layer-below)
- [Draw 3D models on a frameless, transparent canvas over the page's own content](BLUEPRINTS-ScenesAndModels.md#draw-3d-models-on-a-frameless-transparent-canvas-over-the-pages-own-content)
- [Drive a camera with the OrbitController: orbit, pan, zoom, touch and auto-orbit](BLUEPRINTS-ScenesAndModels.md#drive-a-camera-with-the-orbitcontroller-orbit-pan-zoom-touch-and-auto-orbit)
- [Switch a camera between perspective and orthographic](BLUEPRINTS-ScenesAndModels.md#switch-a-camera-between-perspective-and-orthographic)
- [Frame an orbit camera on a model's bounds](BLUEPRINTS-ScenesAndModels.md#frame-an-orbit-camera-on-a-models-bounds)
- [Move the camera on the clock's time instead of the orbit controller](BLUEPRINTS-ScenesAndModels.md#move-the-camera-on-the-clocks-time-instead-of-the-orbit-controller)
- [Draw an overview inset from a second camera into the corner](BLUEPRINTS-ScenesAndModels.md#draw-an-overview-inset-from-a-second-camera-into-the-corner)
- [Build models in two loads that share each texture once](BLUEPRINTS-ScenesAndModels.md#build-models-in-two-loads-that-share-each-texture-once)
- [Build each scene's GPU models from page-wide bytes, one model per name](BLUEPRINTS-ScenesAndModels.md#build-each-scenes-gpu-models-from-page-wide-bytes-one-model-per-name)
- [Place model instances from a scene description and draw them with the ModelRenderer](BLUEPRINTS-ScenesAndModels.md#place-model-instances-from-a-scene-description-and-draw-them-with-the-modelrenderer)
- [Choose models by their bounds without decoding their textures](BLUEPRINTS-ScenesAndModels.md#choose-models-by-their-bounds-without-decoding-their-textures)
- [Normalise models of different sizes and turn each about its own centre](BLUEPRINTS-ScenesAndModels.md#normalise-models-of-different-sizes-and-turn-each-about-its-own-centre)
- [Stretch a model to a given size with its base on the ground](BLUEPRINTS-ScenesAndModels.md#stretch-a-model-to-a-given-size-with-its-base-on-the-ground)
- [Draw objects with levels of detail that dissolve instead of popping](BLUEPRINTS-ScenesAndModels.md#draw-objects-with-levels-of-detail-that-dissolve-instead-of-popping)
- [Turn frustum culling on and off and check what it skipped](BLUEPRINTS-ScenesAndModels.md#turn-frustum-culling-on-and-off-and-check-what-it-skipped)
- [Play model animation clips on the clock and land on the right pose after a seek](BLUEPRINTS-ScenesAndModels.md#play-model-animation-clips-on-the-clock-and-land-on-the-right-pose-after-a-seek)
- [Play a skinned or morphing model's clip from the clock's time](BLUEPRINTS-ScenesAndModels.md#play-a-skinned-or-morphing-models-clip-from-the-clocks-time)
- [Let the visitor pick an animation clip from the model's own list](BLUEPRINTS-ScenesAndModels.md#let-the-visitor-pick-an-animation-clip-from-the-models-own-list)
- [Move actors along paths that are a function of the scene time](BLUEPRINTS-ScenesAndModels.md#move-actors-along-paths-that-are-a-function-of-the-scene-time)
- [Read a node's world position or morph weights from a posed instance](BLUEPRINTS-ScenesAndModels.md#read-a-nodes-world-position-or-morph-weights-from-a-posed-instance)
- [Cast a ray from a canvas point to the ground](BLUEPRINTS-ScenesAndModels.md#cast-a-ray-from-a-canvas-point-to-the-ground)
- [Pick the model under the pointer with a ray](BLUEPRINTS-ScenesAndModels.md#pick-the-model-under-the-pointer-with-a-ray)
- [Label 3D objects with page text that follows them](BLUEPRINTS-ScenesAndModels.md#label-3d-objects-with-page-text-that-follows-them)
- [Host many feature scenes on one shell through a small Demo trait](BLUEPRINTS-ScenesAndModels.md#host-many-feature-scenes-on-one-shell-through-a-small-demo-trait)
- [Publish read-outs from a layer as labelled values with stable ids](BLUEPRINTS-ScenesAndModels.md#publish-read-outs-from-a-layer-as-labelled-values-with-stable-ids)
- [Measure CPU and GPU frame timings with the FrameTimer](BLUEPRINTS-ScenesAndModels.md#measure-cpu-and-gpu-frame-timings-with-the-frametimer)
- [Render a 3D scene of the graphics crate into a texture the animation crate reads](BLUEPRINTS-ScenesAndModels.md#render-a-3d-scene-of-the-graphics-crate-into-a-texture-the-animation-crate-reads)
- [Show an application texture over the frame with a sprite batch on a layer above](BLUEPRINTS-ScenesAndModels.md#show-an-application-texture-over-the-frame-with-a-sprite-batch-on-a-layer-above)

### LightingAndEffects

- [Light a model with the context's default environment and sky](BLUEPRINTS-LightingAndEffects.md#light-a-model-with-the-contexts-default-environment-and-sky)
- [Light a scene with image-based light from a procedural sky](BLUEPRINTS-LightingAndEffects.md#light-a-scene-with-image-based-light-from-a-procedural-sky)
- [Light a scene from an HDR panorama the backend serves, fetched only when chosen](BLUEPRINTS-LightingAndEffects.md#light-a-scene-from-an-hdr-panorama-the-backend-serves-fetched-only-when-chosen)
- [Make an HDR panorama in code and draw it as the background](BLUEPRINTS-LightingAndEffects.md#make-an-hdr-panorama-in-code-and-draw-it-as-the-background)
- [Draw the skybox between the opaque and the blended parts](BLUEPRINTS-LightingAndEffects.md#draw-the-skybox-between-the-opaque-and-the-blended-parts)
- [Render through an HDR target and tone map into the canvas](BLUEPRINTS-LightingAndEffects.md#render-through-an-hdr-target-and-tone-map-into-the-canvas)
- [Choose the tone-map operator and exposure from plain HTML controls](BLUEPRINTS-LightingAndEffects.md#choose-the-tone-map-operator-and-exposure-from-plain-html-controls)
- [Turn rendering options on and off with query parameters](BLUEPRINTS-LightingAndEffects.md#turn-rendering-options-on-and-off-with-query-parameters)
- [Light a scene with point lights and spotlights](BLUEPRINTS-LightingAndEffects.md#light-a-scene-with-point-lights-and-spotlights)
- [Attach a light to a moving bone of an animated model](BLUEPRINTS-LightingAndEffects.md#attach-a-light-to-a-moving-bone-of-an-animated-model)
- [Cast sun shadows over a region and spotlight shadows](BLUEPRINTS-LightingAndEffects.md#cast-sun-shadows-over-a-region-and-spotlight-shadows)
- [Give each instance its own tint, fade, glow and visible parts](BLUEPRINTS-LightingAndEffects.md#give-each-instance-its-own-tint-fade-glow-and-visible-parts)
- [Mark a region in 3D with small glows](BLUEPRINTS-LightingAndEffects.md#mark-a-region-in-3d-with-small-glows)
- [Add glows in the 3D scene and bloom on the HDR path](BLUEPRINTS-LightingAndEffects.md#add-glows-in-the-3d-scene-and-bloom-on-the-hdr-path)
- [Make a glass copy of a model and draw its translucency in two passes](BLUEPRINTS-LightingAndEffects.md#make-a-glass-copy-of-a-model-and-draw-its-translucency-in-two-passes)
- [Switch anti-aliasing (4x MSAA) on and off while the page runs](BLUEPRINTS-LightingAndEffects.md#switch-anti-aliasing-4x-msaa-on-and-off-while-the-page-runs)
- [Run GPU particle systems on the canvas clock](BLUEPRINTS-LightingAndEffects.md#run-gpu-particle-systems-on-the-canvas-clock)
- [Burst particles where the visitor clicks on the ground](BLUEPRINTS-LightingAndEffects.md#burst-particles-where-the-visitor-clicks-on-the-ground)
- [Simulate a pool of water and draw it with the water renderer](BLUEPRINTS-LightingAndEffects.md#simulate-a-pool-of-water-and-draw-it-with-the-water-renderer)
- [Set the water's look, rain and an island](BLUEPRINTS-LightingAndEffects.md#set-the-waters-look-rain-and-an-island)
- [Stir water with the pointer while drags elsewhere still orbit](BLUEPRINTS-LightingAndEffects.md#stir-water-with-the-pointer-while-drags-elsewhere-still-orbit)
- [Draw open-water waves on a lake from the wind](BLUEPRINTS-LightingAndEffects.md#draw-open-water-waves-on-a-lake-from-the-wind)
- [Float an object on the waves](BLUEPRINTS-LightingAndEffects.md#float-an-object-on-the-waves)
- [Leave a wake behind a swimmer on top of open-water waves](BLUEPRINTS-LightingAndEffects.md#leave-a-wake-behind-a-swimmer-on-top-of-open-water-waves)

### ModelAndAssetDelivery

- [Keep the backend's assets in a library of their own as embedded resources](BLUEPRINTS-ModelAndAssetDelivery.md#keep-the-backends-assets-in-a-library-of-their-own-as-embedded-resources)
- [Index embedded files by name when the library is made](BLUEPRINTS-ModelAndAssetDelivery.md#index-embedded-files-by-name-when-the-library-is-made)
- [Read each asset once, on first use, safely from several requests](BLUEPRINTS-ModelAndAssetDelivery.md#read-each-asset-once-on-first-use-safely-from-several-requests)
- [Reference an add-in package from a backend library without its crate copy](BLUEPRINTS-ModelAndAssetDelivery.md#reference-an-add-in-package-from-a-backend-library-without-its-crate-copy)
- [Serve model files unchanged from [WireFile] actions without forming a file path](BLUEPRINTS-ModelAndAssetDelivery.md#serve-model-files-unchanged-from-wirefile-actions-without-forming-a-file-path)
- [Let the backend describe a scene and say where each model comes from](BLUEPRINTS-ModelAndAssetDelivery.md#let-the-backend-describe-a-scene-and-say-where-each-model-comes-from)
- [Build a model in code on the backend and serve it as a model data blob](BLUEPRINTS-ModelAndAssetDelivery.md#build-a-model-in-code-on-the-backend-and-serve-it-as-a-model-data-blob)
- [Build a morph-target model with a weights clip in code](BLUEPRINTS-ModelAndAssetDelivery.md#build-a-morph-target-model-with-a-weights-clip-in-code)
- [Serve fonts by file name so a new font needs no code](BLUEPRINTS-ModelAndAssetDelivery.md#serve-fonts-by-file-name-so-a-new-font-needs-no-code)
- [Decode a picture on the backend and send it in the picture-pixels form](BLUEPRINTS-ModelAndAssetDelivery.md#decode-a-picture-on-the-backend-and-send-it-in-the-picture-pixels-form)
- [Serve a picture as a PNG or JPEG file for the browser to decode](BLUEPRINTS-ModelAndAssetDelivery.md#serve-a-picture-as-a-png-or-jpeg-file-for-the-browser-to-decode)
- [Serve a fixed set of text documents through one action each](BLUEPRINTS-ModelAndAssetDelivery.md#serve-a-fixed-set-of-text-documents-through-one-action-each)
- [Fetch a glTF model and every file it names through the generated client](BLUEPRINTS-ModelAndAssetDelivery.md#fetch-a-gltf-model-and-every-file-it-names-through-the-generated-client)
- [Load a model the backend builds in code from its blob](BLUEPRINTS-ModelAndAssetDelivery.md#load-a-model-the-backend-builds-in-code-from-its-blob)
- [Keep what the page fetched for the life of the page](BLUEPRINTS-ModelAndAssetDelivery.md#keep-what-the-page-fetched-for-the-life-of-the-page)
- [Show a loading line, then a failure message or the GPU scene, from one resource](BLUEPRINTS-ModelAndAssetDelivery.md#show-a-loading-line-then-a-failure-message-or-the-gpu-scene-from-one-resource)
- [Fetch every resource from the backend once before the first scene](BLUEPRINTS-ModelAndAssetDelivery.md#fetch-every-resource-from-the-backend-once-before-the-first-scene)
- [Fetch glTF model files and the files they name from the backend before the page starts](BLUEPRINTS-ModelAndAssetDelivery.md#fetch-gltf-model-files-and-the-files-they-name-from-the-backend-before-the-page-starts)
- [Fetch SVG documents from the backend once and keep them for every scene](BLUEPRINTS-ModelAndAssetDelivery.md#fetch-svg-documents-from-the-backend-once-and-keep-them-for-every-scene)
- [Read Lottie files served by the backend once and keep them by name](BLUEPRINTS-ModelAndAssetDelivery.md#read-lottie-files-served-by-the-backend-once-and-keep-them-by-name)

### Animation-SessionsLayersAndTime

- [Register fonts from backend bytes in one FontRegistry](BLUEPRINTS-Animation-SessionsLayersAndTime.md#register-fonts-from-backend-bytes-in-one-fontregistry)
- [Write a scene as a DemoScene that records into a VectorScene at a given time](BLUEPRINTS-Animation-SessionsLayersAndTime.md#write-a-scene-as-a-demoscene-that-records-into-a-vectorscene-at-a-given-time)
- [Give each scene a header with a shared frame session](BLUEPRINTS-Animation-SessionsLayersAndTime.md#give-each-scene-a-header-with-a-shared-frame-session)
- [Share short shape and track constructors across scenes](BLUEPRINTS-Animation-SessionsLayersAndTime.md#share-short-shape-and-track-constructors-across-scenes)
- [Build the still parts of a scene once and rebuild only the moving layer each frame](BLUEPRINTS-Animation-SessionsLayersAndTime.md#build-the-still-parts-of-a-scene-once-and-rebuild-only-the-moving-layer-each-frame)
- [Draw a second session into part of the frame](BLUEPRINTS-Animation-SessionsLayersAndTime.md#draw-a-second-session-into-part-of-the-frame)
- [Fade a whole composition, or one layer, and draw it with or without its background](BLUEPRINTS-Animation-SessionsLayersAndTime.md#fade-a-whole-composition-or-one-layer-and-draw-it-with-or-without-its-background)
- [Put a scene catalogue on one timeline and drive it from the host's clock](BLUEPRINTS-Animation-SessionsLayersAndTime.md#put-a-scene-catalogue-on-one-timeline-and-drive-it-from-the-hosts-clock)
- [Wrap an AnimationLayer in a canvas renderer of your own](BLUEPRINTS-Animation-SessionsLayersAndTime.md#wrap-an-animationlayer-in-a-canvas-renderer-of-your-own)
- [Map keys on the canvas to pausing, seeking and stepping between scenes](BLUEPRINTS-Animation-SessionsLayersAndTime.md#map-keys-on-the-canvas-to-pausing-seeking-and-stepping-between-scenes)
- [Drive playback from buttons and a scrubber on the same clock](BLUEPRINTS-Animation-SessionsLayersAndTime.md#drive-playback-from-buttons-and-a-scrubber-on-the-same-clock)
- [Define scene starts as named points on the clock and as timeline markers](BLUEPRINTS-Animation-SessionsLayersAndTime.md#define-scene-starts-as-named-points-on-the-clock-and-as-timeline-markers)
- [Stay on one scene by seeking the clock back after the frame](BLUEPRINTS-Animation-SessionsLayersAndTime.md#stay-on-one-scene-by-seeking-the-clock-back-after-the-frame)
- [Hand pointer input to a scene in the frame's own units](BLUEPRINTS-Animation-SessionsLayersAndTime.md#hand-pointer-input-to-a-scene-in-the-frames-own-units)
- [Show the debug overlay over every layer from an empty session](BLUEPRINTS-Animation-SessionsLayersAndTime.md#show-the-debug-overlay-over-every-layer-from-an-empty-session)
- [Show the renderer's statistics and a smoothed frame cost](BLUEPRINTS-Animation-SessionsLayersAndTime.md#show-the-renderers-statistics-and-a-smoothed-frame-cost)
- [Evaluate named easing curves, step functions and CSS cubic-bezier curves](BLUEPRINTS-Animation-SessionsLayersAndTime.md#evaluate-named-easing-curves-step-functions-and-css-cubic-bezier-curves)
- [Lay out a timeline of eased cues and markers and drive a group from it](BLUEPRINTS-Animation-SessionsLayersAndTime.md#lay-out-a-timeline-of-eased-cues-and-markers-and-drive-a-group-from-it)
- [Script a PlaybackController and show a clip's timecode with a DebugOverlay](BLUEPRINTS-Animation-SessionsLayersAndTime.md#script-a-playbackcontroller-and-show-a-clips-timecode-with-a-debugoverlay)
- [Bind keyframe tracks to element properties and let set_time do the rest](BLUEPRINTS-Animation-SessionsLayersAndTime.md#bind-keyframe-tracks-to-element-properties-and-let-set_time-do-the-rest)
- [Bind transforms to elements and to a whole layer, and outline the transformed bounds](BLUEPRINTS-Animation-SessionsLayersAndTime.md#bind-transforms-to-elements-and-to-a-whole-layer-and-outline-the-transformed-bounds)
- [Fade elements one by one or as one group](BLUEPRINTS-Animation-SessionsLayersAndTime.md#fade-elements-one-by-one-or-as-one-group)
- [Add elements once with time windows and let the time decide what exists](BLUEPRINTS-Animation-SessionsLayersAndTime.md#add-elements-once-with-time-windows-and-let-the-time-decide-what-exists)

### Animation-FillsPathsAndEffects

- [Sample a colour ramp and build a gradient fill that matches it](BLUEPRINTS-Animation-FillsPathsAndEffects.md#sample-a-colour-ramp-and-build-a-gradient-fill-that-matches-it)
- [Paint shapes and text with linear and radial gradient fills](BLUEPRINTS-Animation-FillsPathsAndEffects.md#paint-shapes-and-text-with-linear-and-radial-gradient-fills)
- [Draw a path on with TrimEnd and send a marker along it on the same track](BLUEPRINTS-Animation-FillsPathsAndEffects.md#draw-a-path-on-with-trimend-and-send-a-marker-along-it-on-the-same-track)
- [Make a loading ring, a running piece and marching ants from trims and dash offsets](BLUEPRINTS-Animation-FillsPathsAndEffects.md#make-a-loading-ring-a-running-piece-and-marching-ants-from-trims-and-dash-offsets)
- [Move elements along a path and read the tangent back](BLUEPRINTS-Animation-FillsPathsAndEffects.md#move-elements-along-a-path-and-read-the-tangent-back)
- [Morph between shapes and between glyph outlines](BLUEPRINTS-Animation-FillsPathsAndEffects.md#morph-between-shapes-and-between-glyph-outlines)
- [Combine paths as areas: union, intersect, subtract, exclusive or](BLUEPRINTS-Animation-FillsPathsAndEffects.md#combine-paths-as-areas-union-intersect-subtract-exclusive-or)
- [Turn a stroke into a fillable outline while it draws on](BLUEPRINTS-Animation-FillsPathsAndEffects.md#turn-a-stroke-into-a-fillable-outline-while-it-draws-on)
- [Inflate and deflate a shape](BLUEPRINTS-Animation-FillsPathsAndEffects.md#inflate-and-deflate-a-shape)
- [Give an element a shadow, a glow or a blur and animate it](BLUEPRINTS-Animation-FillsPathsAndEffects.md#give-an-element-a-shadow-a-glow-or-a-blur-and-animate-it)
- [Put one shadow under a whole layer and bind it by layer name](BLUEPRINTS-Animation-FillsPathsAndEffects.md#put-one-shadow-under-a-whole-layer-and-bind-it-by-layer-name)
- [Keep a shadow's direction fixed while the element turns](BLUEPRINTS-Animation-FillsPathsAndEffects.md#keep-a-shadows-direction-fixed-while-the-element-turns)
- [Put bloom, vignette and tone curve on a layer as GPU passes, and animate a blur](BLUEPRINTS-Animation-FillsPathsAndEffects.md#put-bloom-vignette-and-tone-curve-on-a-layer-as-gpu-passes-and-animate-a-blur)
- [Transition between two layers on the GPU: dissolve, wipe, slide, push, fade through a colour](BLUEPRINTS-Animation-FillsPathsAndEffects.md#transition-between-two-layers-on-the-gpu-dissolve-wipe-slide-push-fade-through-a-colour)
- [Draw evolving noise on the GPU with NoiseShape](BLUEPRINTS-Animation-FillsPathsAndEffects.md#draw-evolving-noise-on-the-gpu-with-noiseshape)
- [Place things with a seeded DrawingRandom and fill exact noise on the CPU](BLUEPRINTS-Animation-FillsPathsAndEffects.md#place-things-with-a-seeded-drawingrandom-and-fill-exact-noise-on-the-cpu)
- [Draw particle systems as pure functions of the time](BLUEPRINTS-Animation-FillsPathsAndEffects.md#draw-particle-systems-as-pure-functions-of-the-time)
- [Average sub-frames for motion blur on the GPU through the VectorScene](BLUEPRINTS-Animation-FillsPathsAndEffects.md#average-sub-frames-for-motion-blur-on-the-gpu-through-the-vectorscene)

### Animation-TextAndCaptions

- [Align, track and measure a line of text](BLUEPRINTS-Animation-TextAndCaptions.md#align-track-and-measure-a-line-of-text)
- [Show several weights of one variable font](BLUEPRINTS-Animation-TextAndCaptions.md#show-several-weights-of-one-variable-font)
- [Show kerning on and off, and track text without losing kerning](BLUEPRINTS-Animation-TextAndCaptions.md#show-kerning-on-and-off-and-track-text-without-losing-kerning)
- [Lay out a paragraph: wrap, align and draw guides from line metrics](BLUEPRINTS-Animation-TextAndCaptions.md#lay-out-a-paragraph-wrap-align-and-draw-guides-from-line-metrics)
- [Limit text to a box with an ellipsis and vertical centring](BLUEPRINTS-Animation-TextAndCaptions.md#limit-text-to-a-box-with-an-ellipsis-and-vertical-centring)
- [Outline text with clean contours by merging glyph overlaps](BLUEPRINTS-Animation-TextAndCaptions.md#outline-text-with-clean-contours-by-merging-glyph-overlaps)
- [Outline text outside the glyphs, and fill it with a gradient](BLUEPRINTS-Animation-TextAndCaptions.md#outline-text-outside-the-glyphs-and-fill-it-with-a-gradient)
- [Type text out one character at a time with a caret](BLUEPRINTS-Animation-TextAndCaptions.md#type-text-out-one-character-at-a-time-with-a-caret)
- [Fade words in with a soft reveal](BLUEPRINTS-Animation-TextAndCaptions.md#fade-words-in-with-a-soft-reveal)
- [Stagger words or lines into place](BLUEPRINTS-Animation-TextAndCaptions.md#stagger-words-or-lines-into-place)
- [Burn captions from an SRT file into the frame](BLUEPRINTS-Animation-TextAndCaptions.md#burn-captions-from-an-srt-file-into-the-frame)

### Animation-CamerasMasksAndSafeAreas

- [Move a camera over layers with parallax, keeping a HUD fixed to the frame](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#move-a-camera-over-layers-with-parallax-keeping-a-hud-fixed-to-the-frame)
- [Zoom and roll a camera while header layers stay still](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#zoom-and-roll-a-camera-while-header-layers-stay-still)
- [Clip a turning group to a still panel and fade an element in with a time window](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#clip-a-turning-group-to-a-still-panel-and-fade-an-element-in-with-a-time-window)
- [Mask a group, a layer, and a layer through another layer's matte](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#mask-a-group-a-layer-and-a-layer-through-another-layers-matte)
- [Move a mask every frame: a spotlight and a dissolve](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#move-a-mask-every-frame-a-spotlight-and-a-dissolve)
- [Preview safe-area guides over a frame and list what reaches into the unsafe zones](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#preview-safe-area-guides-over-a-frame-and-list-what-reaches-into-the-unsafe-zones)
- [Lay out one scene description for several frame shapes against a safe area](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md#lay-out-one-scene-description-for-several-frame-shapes-against-a-safe-area)

### Animation-PicturesAndSprites

- [Turn the backend's picture-pixels form into an ImageSource](BLUEPRINTS-Animation-PicturesAndSprites.md#turn-the-backends-picture-pixels-form-into-an-imagesource)
- [Draw one picture three ways: backend pixels, a PNG file and a JPEG file](BLUEPRINTS-Animation-PicturesAndSprites.md#draw-one-picture-three-ways-backend-pixels-a-png-file-and-a-jpeg-file)
- [Paint a picture in code and make it an ImageSource](BLUEPRINTS-Animation-PicturesAndSprites.md#paint-a-picture-in-code-and-make-it-an-imagesource)
- [Colour a generated picture with a colour ramp](BLUEPRINTS-Animation-PicturesAndSprites.md#colour-a-generated-picture-with-a-colour-ramp)
- [Fill a picture per pixel on the CPU and let the GPU stretch it](BLUEPRINTS-Animation-PicturesAndSprites.md#fill-a-picture-per-pixel-on-the-cpu-and-let-the-gpu-stretch-it)
- [Draw pixel art sharp with nearest sampling](BLUEPRINTS-Animation-PicturesAndSprites.md#draw-pixel-art-sharp-with-nearest-sampling)
- [Animate a picture's transform, opacity and tint with tracks](BLUEPRINTS-Animation-PicturesAndSprites.md#animate-a-pictures-transform-opacity-and-tint-with-tracks)
- [Rebuild a shape every frame with AnimatedShape](BLUEPRINTS-Animation-PicturesAndSprites.md#rebuild-a-shape-every-frame-with-animatedshape)
- [Cut a sprite sheet and play it by time](BLUEPRINTS-Animation-PicturesAndSprites.md#cut-a-sprite-sheet-and-play-it-by-time)
- [Mark a sprite's current frame with an animated shape](BLUEPRINTS-Animation-PicturesAndSprites.md#mark-a-sprites-current-frame-with-an-animated-shape)

### Animation-FormationsAndCombinedMotion

- [Draw text on by tracing its outlines, then fill it](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#draw-text-on-by-tracing-its-outlines-then-fill-it)
- [Set a line of text along a path and slide it](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#set-a-line-of-text-along-a-path-and-slide-it)
- [Send text along a path as a train of letters that settles in place](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#send-text-along-a-path-as-a-train-of-letters-that-settles-in-place)
- [Roll a wheel over hills along a path](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#roll-a-wheel-over-hills-along-a-path)
- [Fill a shape with dots that spiral in on a schedule](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#fill-a-shape-with-dots-that-spiral-in-on-a-schedule)
- [Heap leaves up from the ground with a swaying fall in a breeze](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#heap-leaves-up-from-the-ground-with-a-swaying-fall-in-a-breeze)
- [Add and multiply motions with combining bindings](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#add-and-multiply-motions-with-combining-bindings)
- [Scale or rotate about a chosen point with a transform anchor](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#scale-or-rotate-about-a-chosen-point-with-a-transform-anchor)
- [Ask a path about points: inside, edge distance, nearest point](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#ask-a-path-about-points-inside-edge-distance-nearest-point)
- [Measure the gap between two areas, one of them moved by an offset](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#measure-the-gap-between-two-areas-one-of-them-moved-by-an-offset)
- [Switch layers on and off with bool tracks](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#switch-layers-on-and-off-with-bool-tracks)
- [Mask with a matte layer that stays hidden](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md#mask-with-a-matte-layer-that-stays-hidden)

### Animation-WipesBlendsAndLooks

- [Rebuild a session from the frame's time and never read a clock](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#rebuild-a-session-from-the-frames-time-and-never-read-a-clock)
- [Float an animation on the web page through a frameless transparent canvas](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#float-an-animation-on-the-web-page-through-a-frameless-transparent-canvas)
- [Rebuild a scene's session when its controls change](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#rebuild-a-scenes-session-when-its-controls-change)
- [Keep a stroke's width fixed while its shape scales](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#keep-a-strokes-width-fixed-while-its-shape-scales)
- [Roughen a path into a hand-drawn line, and let it boil](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#roughen-a-path-into-a-hand-drawn-line-and-let-it-boil)
- [Build a rich test drawing with gradients, effects, a mask and a frame vignette](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#build-a-rich-test-drawing-with-gradients-effects-a-mask-and-a-frame-vignette)
- [Draw one session three ways: as authored, as a line drawing, flat](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#draw-one-session-three-ways-as-authored-as-a-line-drawing-flat)
- [Draw one session over another with a blend mode and an opacity](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#draw-one-session-over-another-with-a-blend-mode-and-an-opacity)
- [Wipe between two renders with a soft straight edge or an iris](BLUEPRINTS-Animation-WipesBlendsAndLooks.md#wipe-between-two-renders-with-a-soft-straight-edge-or-an-iris)

### Animation-VectorSceneAndCoverageText

- [Draw with the low-level VectorScene beside a session's shapes in one scene](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#draw-with-the-low-level-vectorscene-beside-a-sessions-shapes-in-one-scene)
- [Stroke with caps, joins, dashes and marching dashes on the VectorScene](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#stroke-with-caps-joins-dashes-and-marching-dashes-on-the-vectorscene)
- [Fill with linear, radial, two-point radial and sweep gradients](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#fill-with-linear-radial-two-point-radial-and-sweep-gradients)
- [Group draws with a mix mode, a compose mode, an opacity or a clip](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#group-draws-with-a-mix-mode-a-compose-mode-an-opacity-or-a-clip)
- [Paint with an image brush made in code, and draw a turning image](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#paint-with-an-image-brush-made-in-code-and-draw-a-turning-image)
- [Draw small labels as crisp coverage text](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#draw-small-labels-as-crisp-coverage-text)
- [Draw a laid-out text through the VectorScene, clipped or turned a quarter turn](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#draw-a-laid-out-text-through-the-vectorscene-clipped-or-turned-a-quarter-turn)
- [Choose what text shows for characters its font lacks, and read what was missing](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#choose-what-text-shows-for-characters-its-font-lacks-and-read-what-was-missing)
- [Show the renderer's statistics as a scene's read-outs](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md#show-the-renderers-statistics-as-a-scenes-read-outs)

### Animation-SvgAndLottie

- [Draw an SVG document as an element and animate its parts by id](BLUEPRINTS-Animation-SvgAndLottie.md#draw-an-svg-document-as-an-element-and-animate-its-parts-by-id)
- [Play an SVG document's own SMIL or CSS animation at the session's time](BLUEPRINTS-Animation-SvgAndLottie.md#play-an-svg-documents-own-smil-or-css-animation-at-the-sessions-time)
- [List what an SVG document does not draw or play](BLUEPRINTS-Animation-SvgAndLottie.md#list-what-an-svg-document-does-not-draw-or-play)
- [Draw an element made afresh for each moment with AnimatedShape](BLUEPRINTS-Animation-SvgAndLottie.md#draw-an-element-made-afresh-for-each-moment-with-animatedshape)
- [Play a Lottie animation as a session element: loop, ping-pong or a speed](BLUEPRINTS-Animation-SvgAndLottie.md#play-a-lottie-animation-as-a-session-element-loop-ping-pong-or-a-speed)
- [Play one Lottie marker's span and put the markers on the host's clock](BLUEPRINTS-Animation-SvgAndLottie.md#play-one-lottie-markers-span-and-put-the-markers-on-the-hosts-clock)
- [Feed a Lottie image layer the pictures it names](BLUEPRINTS-Animation-SvgAndLottie.md#feed-a-lottie-image-layer-the-pictures-it-names)

### Animation-BrushStrokesAndOwnershipMaps

- [Draw a brushstroke](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#draw-a-brushstroke)
- [Lay out seeded brushstrokes and give each a distinct colour](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#lay-out-seeded-brushstrokes-and-give-each-a-distinct-colour)
- [Paint brushstrokes on one after another](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#paint-brushstrokes-on-one-after-another)
- [Export a hard-edged mask and use it as a plane mask](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#export-a-hard-edged-mask-and-use-it-as-a-plane-mask)
- [Find which element owns each pixel and colour the map on the GPU](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#find-which-element-owns-each-pixel-and-colour-the-map-on-the-gpu)
- [Re-colour an ownership map every frame by uploading only its colour table](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#re-colour-an-ownership-map-every-frame-by-uploading-only-its-colour-table)
- [Turn a picture into a brushstroke mosaic with colour pickup](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#turn-a-picture-into-a-brushstroke-mosaic-with-colour-pickup)
- [Texture strokes in their own axes with plane arithmetic](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#texture-strokes-in-their-own-axes-with-plane-arithmetic)
- [Paint a costly picture every second and dissolve between keyframes](BLUEPRINTS-Animation-BrushStrokesAndOwnershipMaps.md#paint-a-costly-picture-every-second-and-dissolve-between-keyframes)

### Animation-PaintingWithStrokeSets

- [Paint a picture with thousands of brushstrokes in one GPU draw](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#paint-a-picture-with-thousands-of-brushstrokes-in-one-gpu-draw)
- [Make brush tips in code](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#make-brush-tips-in-code)
- [Make a source picture in code once per page and share it](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#make-a-source-picture-in-code-once-per-page-and-share-it)
- [Lay stroke records over a picture on a seeded jittered grid](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#lay-stroke-records-over-a-picture-on-a-seeded-jittered-grid)
- [Lay strokes along a direction field from a picture, from noise or from guides](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#lay-strokes-along-a-direction-field-from-a-picture-from-noise-or-from-guides)
- [Draw a direction field as ticks and a detail map as a wash to check a plan](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#draw-a-direction-field-as-ticks-and-a-detail-map-as-a-wash-to-check-a-plan)
- [Plan a painting in stages that paints itself on as the clock runs](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#plan-a-painting-in-stages-that-paints-itself-on-as-the-clock-runs)
- [Show a painting's stages as named points and live read-outs](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#show-a-paintings-stages-as-named-points-and-live-read-outs)
- [Pull stroke colours through a limited palette and break them stroke by stroke](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#pull-stroke-colours-through-a-limited-palette-and-break-them-stroke-by-stroke)
- [Mix colours in Oklab or Oklch and bind a colour that is a function of time](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#mix-colours-in-oklab-or-oklch-and-bind-a-colour-that-is-a-function-of-time)
- [Pick stroke colours every frame from a live source](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#pick-stroke-colours-every-frame-from-a-live-source)
- [Draw another session into a picture target as a colour or water source](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#draw-another-session-into-a-picture-target-as-a-colour-or-water-source)
- [Anchor strokes to animated parts so they travel with what they depict](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#anchor-strokes-to-animated-parts-so-they-travel-with-what-they-depict)
- [Make strokes boil or flow on the GPU](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#make-strokes-boil-or-flow-on-the-gpu)
- [Turn one painting into another stroke by stroke](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#turn-one-painting-into-another-stroke-by-stroke)
- [Light a painted layer with a canvas weave and paint thickness](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#light-a-painted-layer-with-a-canvas-weave-and-paint-thickness)
- [Rebuild a drawn shape only when the settings that shape it change](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#rebuild-a-drawn-shape-only-when-the-settings-that-shape-it-change)
- [Draw a large still painting from its checkpoints](BLUEPRINTS-Animation-PaintingWithStrokeSets.md#draw-a-large-still-painting-from-its-checkpoints)

### Animation-WaterRipplesAndReflections

- [See a layer through rippling water that is exact under seeking](BLUEPRINTS-Animation-WaterRipplesAndReflections.md#see-a-layer-through-rippling-water-that-is-exact-under-seeking)
- [Drop a stone where the user clicks, at the scene time of the click](BLUEPRINTS-Animation-WaterRipplesAndReflections.md#drop-a-stone-where-the-user-clicks-at-the-scene-time-of-the-click)
- [Float something on the water with the field's CPU twin](BLUEPRINTS-Animation-WaterRipplesAndReflections.md#float-something-on-the-water-with-the-fields-cpu-twin)
- [Mirror a layer below a waterline and refract the bed on the same layer](BLUEPRINTS-Animation-WaterRipplesAndReflections.md#mirror-a-layer-below-a-waterline-and-refract-the-bed-on-the-same-layer)
- [Paint water and its reflection with stroke sets over one ripple field](BLUEPRINTS-Animation-WaterRipplesAndReflections.md#paint-water-and-its-reflection-with-stroke-sets-over-one-ripple-field)
- [Refract a layer through a simulated wave field stirred by the pointer](BLUEPRINTS-Animation-WaterRipplesAndReflections.md#refract-a-layer-through-a-simulated-wave-field-stirred-by-the-pointer)

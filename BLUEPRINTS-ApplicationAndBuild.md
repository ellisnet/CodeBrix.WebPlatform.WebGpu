# CodeBrix.WebPlatform.WebGpu Blueprints: Application and build

These recipes cover the application around the graphics in the GraphicsDemo
sample: two frontend applications - a graphics viewer and an animation
catalogue - behind one ASP.NET Core backend, with a backend library of assets,
a build program and tests. They start with the layout on disk and in the
solution, the Cargo.toml lines that name the WebGpu, Graphics and Animation
crates, the Dioxus.toml and index.html that leave the base path to the build
program, what the build writes into a frontend folder, and a size-first
release profile. The build program recipes give it its commands, find the
sample's folder wherever it was built, reference the host tools for the
machine it runs on, keep one version property per package family, register the
add-ins' crate bundles before materializing, report what each bundle added,
and write the site's notices files after every build.

The page recipes set up the platform's clients, load the generated stylesheet
and an unhashed favicon, size a canvas with classes, lay a legend and
per-scene controls and read-outs over and under it, feed the page from the
render loop and choose a page or a starting scene and time from the address.
The backend recipes keep the build's output out of `wwwroot/`, set the strict
Content-Security-Policy a WebGPU site needs, declare the request marker,
answer an unknown asset name with the standard problem body, give every file a
strong ETag, compress public file answers and record every third-party asset
pack. The two-frontend recipes declare the named applications, put a page of
your own at the site root, build or serve one application at a time, decide
where to cut a site and where shared state lives, link between applications
and keep their caches apart. The last group tests the assets library, the
models built in code and the scene layout on the backend, and checks GPU
results and pixels in the page.

Reach for this file when you are starting a WebGpu application, adding a
second frontend behind the same backend, or deciding how to test it.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Lay out the solution with the build program and the tests in folders of their own](#lay-out-the-solution-with-the-build-program-and-the-tests-in-folders-of-their-own)
- [Name the WebGpu and Graphics crates in a frontend's Cargo.toml](#name-the-webgpu-and-graphics-crates-in-a-frontends-cargotoml)
- [Name the WebGpu and Animation crates in an animation frontend's Cargo.toml](#name-the-webgpu-and-animation-crates-in-an-animation-frontends-cargotoml)
- [Keep Dioxus.toml to the page title and let the build program give the base path](#keep-dioxustoml-to-the-page-title-and-let-the-build-program-give-the-base-path)
- [Know what the build writes into a frontend folder, including a vendor folder shared with another frontend](#know-what-the-build-writes-into-a-frontend-folder-including-a-vendor-folder-shared-with-another-frontend)
- [Give the WebAssembly release build a size-first profile](#give-the-webassembly-release-build-a-size-first-profile)
- [Write a build program with check, generate, build, run and serve commands](#write-a-build-program-with-check-generate-build-run-and-serve-commands)
- [Find the application's folder from the build program wherever it was built](#find-the-applications-folder-from-the-build-program-wherever-it-was-built)
- [Reference the host-tools package for the machine the build program runs on](#reference-the-host-tools-package-for-the-machine-the-build-program-runs-on)
- [Keep one version property per package family in every project file](#keep-one-version-property-per-package-family-in-every-project-file)
- [Register the WebGpu add-ins' crate bundles in the build program before materializing](#register-the-webgpu-add-ins-crate-bundles-in-the-build-program-before-materializing)
- [Report what each crate bundle added and what it shared](#report-what-each-crate-bundle-added-and-what-it-shared)
- [Write the site's notices files after every build](#write-the-sites-notices-files-after-every-build)
- [Set up the platform's clients on the first render](#set-up-the-platforms-clients-on-the-first-render)
- [Load the generated Tailwind stylesheet and an unhashed favicon from the root component](#load-the-generated-tailwind-stylesheet-and-an-unhashed-favicon-from-the-root-component)
- [Size and frame a canvas with classes the page passes in](#size-and-frame-a-canvas-with-classes-the-page-passes-in)
- [Lay an HTML legend over the canvas without stealing its input](#lay-an-html-legend-over-the-canvas-without-stealing-its-input)
- [Declare a scene's controls as data and render them from one component](#declare-a-scenes-controls-as-data-and-render-them-from-one-component)
- [Give a scene its own controls, legend and read-outs on the page](#give-a-scene-its-own-controls-legend-and-read-outs-on-the-page)
- [Mark the current item and keep it in view inside its own scroll box](#mark-the-current-item-and-keep-it-in-view-inside-its-own-scroll-box)
- [Feed the page a signal from the render loop](#feed-the-page-a-signal-from-the-render-loop)
- [Re-render markup that reads shared RefCell state by bumping a revision signal](#re-render-markup-that-reads-shared-refcell-state-by-bumping-a-revision-signal)
- [Hold resources fetched once at start-up where every scene can reach them](#hold-resources-fetched-once-at-start-up-where-every-scene-can-reach-them)
- [Choose between two pages of one frontend from the address, without a router](#choose-between-two-pages-of-one-frontend-from-the-address-without-a-router)
- [Start at a scene, a time and a paused clock from the address](#start-at-a-scene-a-time-and-a-paused-clock-from-the-address)
- [Keep the build's output out of wwwroot and switch off static web assets](#keep-the-builds-output-out-of-wwwroot-and-switch-off-static-web-assets)
- [Set the strict Content-Security-Policy a WebGPU site needs](#set-the-strict-content-security-policy-a-webgpu-site-needs)
- [Declare the request marker in a declarations file of its own](#declare-the-request-marker-in-a-declarations-file-of-its-own)
- [Answer an unknown asset name with the standard problem body that says what exists](#answer-an-unknown-asset-name-with-the-standard-problem-body-that-says-what-exists)
- [Give every served file a strong ETag and let caches revalidate it](#give-every-served-file-a-strong-etag-and-let-caches-revalidate-it)
- [Compress the backend's file answers when they are public assets](#compress-the-backends-file-answers-when-they-are-public-assets)
- [Record every third-party asset pack in a notices file of the application's own](#record-every-third-party-asset-pack-in-a-notices-file-of-the-applications-own)
- [Declare two named frontend applications that share one backend](#declare-two-named-frontend-applications-that-share-one-backend)
- [Put a page of your own at the site root when every application has a name](#put-a-page-of-your-own-at-the-site-root-when-every-application-has-a-name)
- [Build one frontend application of several and leave the others in place](#build-one-frontend-application-of-several-and-leave-the-others-in-place)
- [Work on one application of a split site](#work-on-one-application-of-a-split-site)
- [Decide where to cut: one application per kind of visitor and per set of add-in crates](#decide-where-to-cut-one-application-per-kind-of-visitor-and-per-set-of-add-in-crates)
- [Plan the site's addresses: a root application or a page of your own at /](#plan-the-sites-addresses-a-root-application-or-a-page-of-your-own-at-)
- [Share components of your own between applications through a path crate](#share-components-of-your-own-between-applications-through-a-path-crate)
- [Serve fonts and other shared files once, from the backend, for every application](#serve-fonts-and-other-shared-files-once-from-the-backend-for-every-application)
- [Decide where state that several applications need lives](#decide-where-state-that-several-applications-need-lives)
- [Link into another application and hand it what to open in the address](#link-into-another-application-and-hand-it-what-to-open-in-the-address)
- [Keep one look across applications without a shared stylesheet](#keep-one-look-across-applications-without-a-shared-stylesheet)
- [Cache each application on its own](#cache-each-application-on-its-own)
- [Decide which projects get tests, and keep the fast ones apart from the container ones](#decide-which-projects-get-tests-and-keep-the-fast-ones-apart-from-the-container-ones)
- [Gather every problem into a list and assert the list is empty](#gather-every-problem-into-a-list-and-assert-the-list-is-empty)
- [Test an asset library: what it serves, what it refuses, and that it reads once](#test-an-asset-library-what-it-serves-what-it-refuses-and-that-it-reads-once)
- [Prove a model file's external files and clips exist by reading its JSON chunk](#prove-a-model-files-external-files-and-clips-exist-by-reading-its-json-chunk)
- [Test a model built in code and that its blob is the same every time](#test-a-model-built-in-code-and-that-its-blob-is-the-same-every-time)
- [Pin the backend's scene layout to its placement formulas](#pin-the-backends-scene-layout-to-its-placement-formulas)
- [Check the graphics crate's async texture and buffer paths](#check-the-graphics-crates-async-texture-and-buffer-paths)
- [Check the GPU wave field against its CPU twin in the page](#check-the-gpu-wave-field-against-its-cpu-twin-in-the-page)
- [Work out the colour a pixel should show after tone mapping, on the CPU](#work-out-the-colour-a-pixel-should-show-after-tone-mapping-on-the-cpu)
- [Check a scene's pixels at sample points from the page](#check-a-scenes-pixels-at-sample-points-from-the-page)
- [Declare sample points that a pixel run-check reads for a scene](#declare-sample-points-that-a-pixel-run-check-reads-for-a-scene)
- [Give a scene a pixel check of its own](#give-a-scene-a-pixel-check-of-its-own)

## Related blueprints

- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - the device and the canvas host the page wraps
- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - the backend's assets library and the frontends' fetching, which these serving and caching recipes support
- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - what the graphics frontend draws
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - what the animation frontend draws
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Project layout and crates

### Lay out the solution with the build program and the tests in folders of their own

**When you want this.** One solution file should open the backend, its libraries,
the tests and the build program, with the documents that describe the
application.

**The shape.** A `.slnx` with a Solution Items folder (the maintainer file and
the notices), a /Build/ folder for the build program, the backend projects at
the top, and a /Tests/ folder. The frontends are Rust crates and are not in the
solution.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/GraphicsDemo.slnx -->
<Solution>
  <Folder Name="/Solution Items/">
    <File Path="MAINTAINER-README.txt" />
    <File Path="THIRD-PARTY-NOTICES.txt" />
  </Folder>
  <Folder Name="/Build/">
    <Project Path="build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj" />
  </Folder>
  <Project Path="backend/GraphicsDemo.Api/GraphicsDemo.Api.csproj" />
  <Project Path="backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj" />
  <Folder Name="/Tests/">
    <Project Path="tests/GraphicsDemo.Assets.Tests/GraphicsDemo.Assets.Tests.csproj" />
  </Folder>
</Solution>
```

**Watch for.**
- `dotnet build GraphicsDemo.slnx` builds the backend, the library, the tests and
  the build program; it builds no frontend - only the build program does.
- On disk: `backend/<App>.Api`, `backend/<App>.Assets`, `build/<App>.BuildFrontend`,
  `frontends/<name>/`, `tests/<App>.Assets.Tests`.

### Name the WebGpu and Graphics crates in a frontend's Cargo.toml

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Cargo.toml

**When you want this.** A frontend application draws with WebGPU through the
WebGpu add-in's crates.

**The shape.** The frontend names `codebrix-webgpu` (the context, the canvas
host, the maths; it re-exports `wgpu` and `glam`) and, to use the graphics
library, `codebrix-webgpu-graphics`, by version only - the build program
registers the crate bundles that carry them, and cargo builds offline from
the vendored folder. Browser bindings the application uses directly come from
`web-sys` at the version the platform's crate set carries, with only the
features it needs.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Cargo.toml
[dependencies]
# The platform's shared crate (the one set-up call, REST transport, SignalR client), written
# into `platform/` by the build program; the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "document", "mounted", "asset"] }
serde = { version = "...", features = ["derive"] }
serde_json = "..."
# The WebGPU context, the canvas host with its layers and clock, and the maths, from the
# CodeBrix.WebPlatform.WebGpu package's crate bundle (the build program registers it). It
# re-exports wgpu (WebGPU in the browser only, no WebGL) and glam, so the application names
# neither itself.
codebrix-webgpu = "..."
# The graphics library - the GraphicsContext, resources, pipelines and frames of
# CodeBrix.WebGpu.Graphics - from the CodeBrix.WebPlatform.WebGpu.Graphics package's crate bundle
# (the build program registers it, and with it the WebGpu package's bundle it builds on). The
# application uses its glTF loader (GltfDocument, GltfModelSet), end_opaque / end_blended, panning
# (set_viewport), lights, shadows, culling, effects, multisampling (CanvasFrameTarget) and level
# of detail.
codebrix-webgpu-graphics = "..."
# The browser bindings the Viewer scene reads its query switches (?ldr, ?no-skybox) and the page's
# clock (for a build-time read-out) through - the version the platform's crate set carries.
web-sys = { version = "...", features = ["Document", "DomRect", "Element", "Location", "Performance", "Window"] }
```

The versions are elided here; the frontend's own Cargo.toml is the source of
truth for them.

```toml
# From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Cargo.toml
[features]
# Hot reload for `dx serve`; never enabled for a build that ships.
devtools = ["dioxus/devtools"]

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# No `strip`: wasm-bindgen needs the custom sections the linker writes; wasm-opt shrinks the file afterwards.
```

**Watch for.**
- Do not name `wgpu` or `glam` yourself; use `codebrix_webgpu::wgpu` and
  `codebrix_webgpu::glam`. A frontend that must name `wgpu` takes the
  version the package carries with `default-features = false` and the
  features `std`, `webgpu`, `wgsl` only (other features need crates the
  bundle does not carry, so an offline build stops).
- The application's own Cargo.toml (and the bundle the build program
  registers) is the source of truth for the exact crate versions.
- The `platform/` folder, `.cargo/config.toml` and `src/generated/` are
  written by the build (each with its own `.gitignore`); never edit or commit
  them.

**See also.** AGENT-README.txt, "THE FRONTEND SIDE"; "Register the WebGpu
add-ins' crate bundles in the build program before materializing" for the
build program that registers the bundles.

### Name the WebGpu and Animation crates in an animation frontend's Cargo.toml

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Cargo.toml (the same lines with the Graphics crate as its main library)

**When you want this.** A frontend that draws 2D animation on a WebGPU canvas.
The Animation crate is not a crate the application fetches itself: it arrives
in the crate bundle of the CodeBrix.WebPlatform.WebGpu.Animation package, which
the build program registers, and the frontend only names it in its own
Cargo.toml.

**The shape.** Three things go into `[dependencies]` beside Dioxus: the
platform's shared crate by path (the build program writes it into
`platform/`), `codebrix-webgpu` (the WebGPU context, the canvas host with its
layers and its one clock, the maths; it re-exports wgpu and glam) and
`codebrix-webgpu-animation` (the drawing session, shapes, text, timelines and
the 2D renderer). The Animation crate re-exports kurbo and peniko, so a
frontend uses `codebrix_webgpu_animation::kurbo` rather than naming those
crates. A frontend that also draws a 3D source names `codebrix-webgpu-graphics`
as well; web-sys is named with exactly the browser features the frontend
touches.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Cargo.toml
[dependencies]
# The platform's shared crate (the one set-up call, REST transport, SignalR client), written
# into `platform/` by the build program; the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "document", "mounted", "asset"] }
serde = { version = "...", features = ["derive"] }
serde_json = "..."
# The WebGPU context, the canvas host with its layers and clock, and the maths, from the
# CodeBrix.WebPlatform.WebGpu package's crate bundle. It re-exports wgpu and glam.
codebrix-webgpu = "..."
# The animation library - the drawing session, shapes, text, gradient fills, fades, pictures, sprites,
# masks, effects, easing, colour ramps, timelines and the 2D renderer - from the CodeBrix.WebPlatform.WebGpu.Animation package's
# crate bundle.
codebrix-webgpu-animation = "..."
```

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Cargo.toml
# The page address (which scene starts, ?scene=...&t=...&paused=1).
web-sys = { version = "...", features = ["Document", "DomRect", "Element", "Location", "Performance", "Window"] }

[features]
# Hot reload for `dx serve`; never enabled for a build that ships.
devtools = ["dioxus/devtools"]
```

**Watch for.**
- Do not add kurbo or peniko to the frontend's own Cargo.toml: use the
  Animation crate's re-exports, so there is one copy built with the crate.
- The `devtools` feature exists only for `dx serve` hot reload; a build that
  ships never turns it on.
- The build program must register the Animation package's bundle
  (`AnimationCrates.Register()`, which registers the WebGpu bundle first);
  naming the crate here without that registration leaves cargo nothing to
  build it from.

**See also.** AGENT-README.txt, "THE codebrix-webgpu-animation CRATE";
"Register the WebGpu add-ins' crate bundles in the build program before
materializing".

### Keep Dioxus.toml to the page title and let the build program give the base path

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Dioxus.toml

**When you want this.** A frontend served below a path of the backend
(`/animation` here), where the application's name must be written in exactly
one place.

**The shape.** Dioxus.toml names the crate and sets only the title that fills
`{app_title}` in index.html. The base path is not in it: the build program
hands dx the application's name. Anything the browser must find before the
application starts - the favicon - is linked in index.html under that name.

**Code.**

```toml
# From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Dioxus.toml
# Settings for `dx` (the Dioxus build tool). Only the page title is set here (it fills
# `{app_title}` in index.html). The application's base path is NOT set here: the build program
# gives dx the application's name, so the name is written in one place only.
[application]
name = "graphicsdemo-animation"

[web.app]
title = "Animation"
```

```html
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/index.html -->
<!DOCTYPE html>
<html lang="en" class="scheme-dark bg-slate-950">
    <head>
        <title>{app_title}</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
        <!-- The address starts with this application's name, as the build program gives it to dx. -->
        <link rel="icon" type="image/x-icon" href="/animation/assets/favicon.ico">
    </head>
    <body class="min-h-dvh bg-slate-950 font-sans text-slate-100 antialiased">
        <div id="main"></div>
    </body>
</html>
```

**Watch for.** The `html` and `body` elements carry Tailwind classes of their
own (the dark scheme, the page background and text colour), so the page has its
look before the application has rendered anything.

### Know what the build writes into a frontend folder, including a vendor folder shared with another frontend

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics (the frontend that holds the vendor folder)

**When you want this.** You open a frontend folder after a build and want to
know which files are yours. Or you have two frontends behind one backend and
want them to build from one set of vendored crates.

**The shape.** The platform's FrontendBuilder writes `.cargo/config.toml`,
`platform/` (the shared crate, and in one frontend the vendor folder),
`src/generated/` (the client code the BackendMapper generates from the
backend) and `assets/generated/` (the stylesheet). Each of those folders gets
its own `.gitignore` that ignores everything in it, itself included, so
nothing the build writes shows in git and the root `.gitignore` needs no rule.
The cargo configuration replaces crates.io with the vendored folder and turns
the network off. Here the animation frontend's configuration points at the
graphics frontend's vendor folder: the two frontends share one vendor folder.
The file below is build output; it is shown so you know what it holds, never
to be edited.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/.cargo/config.toml
# Written by CodeBrix.WebPlatform.FrontendBuilder when the frontend is materialized.
# Build output: never edit it and do not commit it; it is rewritten from the build program's
# options (PlatformFrontendOptions.CrateMode) every time.
# ...
[source.crates-io]
replace-with = "codebrix-webplatform-crates"

[source.codebrix-webplatform-crates]
directory = "../graphics/platform/vendor"

[net]
offline = true

# The platform's shared crate by NAME: a path crate of the application's own that names
# codebrix-webplatform or codebrix-webplatform-types by version gets this frontend's own copy, the
# crate the frontend compiles in, so that their types are the same.
[patch.crates-io]
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
codebrix-webplatform-types = { path = "platform/codebrix-webplatform/types" }
```

The generated client folder ignores itself the same way (this file is written
by the build):

```text
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/generated/.gitignore
# Written by CodeBrix.WebPlatform.BackendMapper: this folder is generated code (build output).
# Git ignores everything in it, this file included. Never edit or commit what is here; it is
# generated again from the backend, and this file is written again when it is missing.
*
```

**Watch for.**
- With the crate mode the sample's build program uses, every crate must come
  from the vendor folder: a crate of the application's own that is not there is
  an error. To add crates from outside, the build program switches its crate
  mode (`CrateMode.ApplicationAddsCrates`); the config comment says so.
- The `[patch.crates-io]` lines make a path crate of the application's own that
  names the platform's shared crate by version get this frontend's copy, so the
  types are the same.
- The frontend's own `Cargo.lock` is committed; the folders above are not.

### Give the WebAssembly release build a size-first profile

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Cargo.toml, and the frontend Cargo.toml of every CodeBrix.WebPlatform sample

**When you want this.** Any frontend that ships: the `.wasm` file is the page's
largest download, and the release profile decides much of its size.

**The shape.** The frontend's own Cargo.toml carries the release profile:
optimize for size, link-time optimization, one code-generation unit, abort on
panic. The build then runs wasm-opt over the result.

**Code.**

```toml
# From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Cargo.toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# No `strip`: wasm-bindgen needs the custom sections the linker writes; wasm-opt shrinks the file afterwards.
```

**Watch for.** Do not add `strip` to the profile: wasm-bindgen needs the custom
sections the linker writes, and wasm-opt shrinks the file afterwards anyway.

## The build program

### Write a build program with check, generate, build, run and serve commands

**Also seen in.** CodeBrix.WebPlatform/samples/WorkSite/build/WorkSite.BuildFrontend/Program.cs; CodeBrix.WebPlatform/samples/ApplicationSplitter/build/ApplicationSplitter.BuildFrontend/Program.cs

**When you want this.** One small console program should be the only way anyone
builds the frontends: check the machine, write the generated code and crates,
build one or all applications into the backend, start the site, or run the dev
server with hot reload.

**The shape.** `Main` registers the bundles, finds the sample's folder, makes one
`PlatformFrontend` from the options, and switches on the first argument. Ctrl+C
cancels a token passed to every call. A `FrontendBuildException` becomes its
message on stderr and exit code 1. `run` builds and then starts the backend with
`dotnet run` in Release at a fixed URL.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    private const string Usage = """
        Usage: dotnet run --project build/GraphicsDemo.BuildFrontend -- <command>

          check            say what this machine has and what it lacks for a build
          generate         write the generated client code, the shared crate and the crates
                           (the platform's and the bundles') into the two frontends (after
                           this, plain cargo works there)
          build [name] [--debug]
                           generate, then build the two frontends into the backend project's
                           frontend-built folder; with a name (graphics or animation) only that
                           one, leaving the other's output in place
          run [--debug]    build, then start the backend (http://localhost:5220/)
          serve <name>     generate, then run `dx serve` (hot reload) for one application:
                           graphics or animation
        """;
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    /// <summary>Runs one command.</summary>
    /// <param name="args">The command and its options.</param>
    /// <returns>0 when it worked.</returns>
    public static async Task<int> Main(string[] args)
    {
        using var stop = new CancellationTokenSource();
        Console.CancelKeyPress += (_, e) =>
        {
            e.Cancel = true;
            stop.Cancel();
        };

        // The crate bundles: registered BEFORE anything is materialized, or a frontend's
        // dependency on them is "no matching package". The Graphics and Animation packages each
        // register the WebGpu package's bundle first (wgpu, glam, codebrix-webgpu; once), then
        // their own (codebrix-webgpu-graphics; codebrix-webgpu-animation with kurbo and peniko).
        GraphicsCrates.Register();
        AnimationCrates.Register();

        var root = FindSampleRoot();
        var frontend = new PlatformFrontend(CreateOptions(root, Console.Out));
        var configuration = args.Contains("--debug") ? FrontendConfiguration.Debug : FrontendConfiguration.Release;
        try
        {
            switch (args.FirstOrDefault())
            {
                case "check":
                    var report = await frontend.CheckPrerequisitesAsync(stop.Token);
                    foreach (var item in report.Items)
                    {
                        Console.WriteLine($"  {item.Kind,-12} {item.Status,-8} {item.Message}");
                    }

                    return report.Items.All(i => i.Status != PrerequisiteStatus.Missing) ? 0 : 1;

                case "generate":
                    await MaterializeAsync(frontend, stop.Token);
                    return 0;

                case "build":
                    await BuildAsync(frontend, root, Name(args), configuration, stop.Token);
                    return 0;

                case "run":
                    await BuildAsync(frontend, root, null, configuration, stop.Token);
                    return Run("dotnet", $"run --project \"{BackendProject(root)}\" --configuration Release --no-launch-profile --urls {Url}", root);

                case "serve":
                    await MaterializeAsync(frontend, stop.Token);
                    return await frontend.ServeAsync(Name(args), stop.Token);

                default:
                    Console.WriteLine(Usage);
                    return args.Length == 0 ? 0 : 2;
            }
        }
        catch (FrontendBuildException exception)
        {
            Console.Error.WriteLine();
            Console.Error.WriteLine(exception.Message);
            return 1;
        }
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    private static int Run(string program, string arguments, string workingDirectory)
    {
        using var process = Process.Start(new ProcessStartInfo(program, arguments) { WorkingDirectory = workingDirectory, UseShellExecute = false });
        process.WaitForExit();
        return process.ExitCode;
    }
```

**Watch for.**
- `MaterializeAsync` runs before `BuildAsync` and `ServeAsync`; neither does it
  by itself.
- `check` returns 1 when any prerequisite is Missing, so a script can stop on it.
- `--debug` switches the configuration; a Debug build is not compressed unless
  the options say so.
- After `generate`, plain `cargo check --target wasm32-unknown-unknown` works in
  each frontend folder, offline. On a fresh clone the frontends do not compile
  until `generate` has run once.

### Find the application's folder from the build program wherever it was built

**When you want this.** The build program needs the solution's folder to find the
backend project and the frontends, and it may be run with `dotnet run --project`
from the repository, or built elsewhere with `--artifacts-path`.

**The shape.** Walk up from the program's own folder, then from the current
folder, until a folder holds the solution file; otherwise throw with a message
that says where to run it from.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    private static string BackendProject(string root)
        => Path.Combine(root, "backend", "GraphicsDemo.Api", "GraphicsDemo.Api.csproj");

    /// <summary>
    /// The sample's folder (the one with GraphicsDemo.slnx): above the program's own folder, or -
    /// when the program was built elsewhere, with --artifacts-path - the current folder or one
    /// above it.
    /// </summary>
    private static string FindSampleRoot()
    {
        foreach (var start in new[] { AppContext.BaseDirectory, Directory.GetCurrentDirectory() })
        {
            for (var directory = new DirectoryInfo(start); directory != null; directory = directory.Parent)
            {
                if (File.Exists(Path.Combine(directory.FullName, "GraphicsDemo.slnx")))
                {
                    return directory.FullName;
                }
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with GraphicsDemo.slnx) was not found above " + AppContext.BaseDirectory + " or the current folder. Run the build program from inside the sample's folder.");
    }
```

### Reference the host-tools package for the machine the build program runs on

**When you want this.** The build program needs `dx` and `wasm-bindgen`, which
come prebuilt in a per-platform host-tools package. Each developer's machine
should restore only its own.

**The shape.** One `ItemGroup` per supported operating system and processor
architecture, each conditioned on MSBuild's `IsOSPlatform` and the process
architecture, each referencing that platform's host-tools package at the
platform's package version. The package copies its programs beside the build
program (`frontend-tools/<rid>/`).

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj -->
  <!--
    dx and wasm-bindgen: the host-tools package of the machine this program is built and run on.
    All five are named, each only on its own platform; the package copies its programs beside
    this program (frontend-tools/<rid>/).
  -->
  <ItemGroup Condition="$([MSBuild]::IsOSPlatform('Linux')) And '$([System.Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture)' == 'X64'">
    <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder.LinuxX64.ApacheLicenseForever" Version="$(WebPlatformPackageVersion)" />
  </ItemGroup>
```

**Watch for.**
- The other four item groups (Linux Arm64, Windows x64, macOS Arm64 and x64)
  have the same shape; copy all five so the program restores on every
  developer machine.
- No C compiler is needed: the host tools are prebuilt, and the packaged
  Tailwind comes through the Styling package dependency.

### Keep one version property per package family in every project file

**When you want this.** The platform's packages must all be one version, and the
WebGpu add-in's three packages pin each other exactly; several project files
reference them.

**The shape.** Each project file defines a property per family
(`WebPlatformPackageVersion`, `WebGpuPackageVersion`) and every package reference
of that family uses `Version="$(...)"`. The comment says where else the same
value must be set.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj -->
    <!--
      ONE version for every CodeBrix.WebPlatform package, and the ONE version of this
      repository's own packages (WebGpu, Graphics and Animation are built and published together
      and pin each other exactly); all of them are published and come from nuget.org. The sample
      takes this repository's packages as PACKAGES, never as project references into src/: it
      consumes them exactly as any application does.
    -->
```

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj -->
    <!--
      The ONE version of this repository's own packages, the same value as in the build program's
      project file (build/GraphicsDemo.BuildFrontend): published, from nuget.org. The sample takes
      this repository's packages as PACKAGES, never as project references into src/.
    -->
```

**Watch for.**
- The backend, the assets library and the build program must agree; the
  MAINTAINER-README names both files that carry `WebGpuPackageVersion`.
- The sample takes the add-ins as packages, never as project references into
  the repository's `src/`: it consumes them exactly as an application does.
- The add-in packages pin the platform's Core package exactly; take the
  FrontendBuilder of the same version, or restore reports a conflict.

### Register the WebGpu add-ins' crate bundles in the build program before materializing

**When you want this.** Your frontends use `codebrix-webgpu`,
`codebrix-webgpu-graphics` or `codebrix-webgpu-animation`. Those crates (and wgpu,
glam and the rest) are not on the platform's crate list: the add-in packages
bring them as crate bundles, and the build program must register them.

**The shape.** The build program references the add-in packages; each package
copies its crate folder (the archive and its notices) beside the program. The
program calls `GraphicsCrates.Register()` and `AnimationCrates.Register()` before
`MaterializeAsync`; each registers the WebGpu package's bundle first, once. The
frontends then name the crates in their `Cargo.toml` with no path and no git
source, and build offline in the default crate mode.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj -->
    <!--
      CodeBrix.WebPlatform.FrontendBuilder brings Core, BackendMapper, WasmShrink (wasm-opt),
      CodeBrix.LibGit2 and CodeBrix.RustTools with it, and copies the platform's crates beside
      this program (frontend-crates/).
    -->
```

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj -->
    <!--
      The wgpu crates and the first-party crate codebrix-webgpu, as a crate bundle: the package
      copies webgpu-crates/ (the archive and its notices) beside this program, and Program
      registers the bundle before materializing.
    -->
```

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj -->
    <!--
      The graphics crate codebrix-webgpu-graphics, as a crate bundle: the package copies
      webgpu-graphics-crates/ beside this program, and Program registers it (GraphicsCrates.Register
      registers the WebGpu bundle first).
    -->
```

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj -->
    <!--
      The animation crates (codebrix-webgpu-animation and the third-party crates only it needs:
      kurbo, peniko and what they bring), as a crate bundle: the package copies
      webgpu-animation-crates/ beside this program, and Program registers it
      (AnimationCrates.Register registers the WebGpu bundle first; once, whichever comes first).
    -->
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
        // The crate bundles: registered BEFORE anything is materialized, or a frontend's
        // dependency on them is "no matching package". The Graphics and Animation packages each
        // register the WebGpu package's bundle first (wgpu, glam, codebrix-webgpu; once), then
        // their own (codebrix-webgpu-graphics; codebrix-webgpu-animation with kurbo and peniko).
        GraphicsCrates.Register();
        AnimationCrates.Register();
```

The frontend's side, in its `Cargo.toml`:

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Cargo.toml
# The WebGPU context, the canvas host with its layers and clock, and the maths, from the
# CodeBrix.WebPlatform.WebGpu package's crate bundle. It re-exports wgpu and glam.
codebrix-webgpu = "..."
# The animation library - the drawing session, shapes, text, gradient fills, fades, pictures, sprites,
# masks, effects, easing, colour ramps, timelines and the 2D renderer - from the CodeBrix.WebPlatform.WebGpu.Animation package's
# crate bundle.
codebrix-webgpu-animation = "..."
```

**Watch for.**
- Nothing registers itself: a package that is only referenced adds no crate.
  Registering after materializing gives the frontend "no matching package".
- Calling both registrations is safe; the WebGpu bundle is registered once. The
  sample registers both bundles for both frontends; each frontend names only
  the crates it uses.
- The frontends never name `wgpu`, `glam` or `wasm-bindgen` themselves:
  `codebrix-webgpu` re-exports wgpu and glam.
- `CrateMode.PlatformCratesOnly` (set in `CreateOptions`) keeps the build to the
  platform's crates and the registered bundles, offline.
- A bundle that carries a crate in a different version from the platform's, or
  another bundle's, stops the build with one `FrontendBuildException` listing
  every such crate; the add-in packages are chosen to meet that rule with the
  platform version they pin.

**See also.** CodeBrix.WebPlatform.WebGpu AGENT-README, THE BUILD PROGRAM SIDE;
the platform's AGENT-README, CRATE BUNDLES.

### Report what each crate bundle added and what it shared

**When you want this.** You register several bundles and want to see, on every
`generate` and `build`, which crates each one added to the vendor folder and
which ones the platform or an earlier bundle already carried identically.

**The shape.** `MaterializeAsync` returns a result whose `CrateBundles` holds one
outcome per bundle, with `Name`, `Origin` ("<package> <version>"),
`AddedCrates` and `SharedCrates`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    private static async Task MaterializeAsync(PlatformFrontend frontend, CancellationToken cancellationToken)
    {
        var materialized = await frontend.MaterializeAsync(cancellationToken);
        // What the crate bundles brought: the crates each one added to the vendor folder, and the
        // ones the platform (or an earlier bundle) already carried identically, of which one
        // copy is kept.
        foreach (var bundle in materialized.CrateBundles)
        {
            Console.WriteLine($"  crate bundle \"{bundle.Name}\" from {bundle.Origin}: {bundle.AddedCrates.Count} crates added, {bundle.SharedCrates.Count} shared");
            Console.WriteLine("    added:  " + string.Join(", ", bundle.AddedCrates));
            Console.WriteLine("    shared: " + string.Join(", ", bundle.SharedCrates));
        }
    }
```

**Watch for.**
- A shared crate is kept once: this is the sample's proof that bundles carrying
  the same crates (the Graphics and Animation bundles both build on the WebGpu
  one) are merged into one copy.

### Write the site's notices files after every build

**Also seen in.** CodeBrix.WebPlatform.WebGpu/AGENT-README.txt (NOTICES FOR A BUILT SITE, the same call shape); CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/wwwroot/index.html links to both files

**When you want this.** The crates compiled into the WebAssembly (the platform's
and every bundle's) and the third-party assets the backend serves both need
their notices published with the site.

**The shape.** After every build, the build program calls
`PlatformFrontend.WriteBuiltFile` into the backend's `frontend-built/` folder:
one THIRD-PARTY-NOTICES.txt joining `PlatformCrates.ReadNotices()` with each
bundle's `ReadNotices()`, and a copy of the sample's own notices file as
SAMPLE-THIRD-PARTY-NOTICES.txt. `WriteBuiltFile` gives them the compressed
copies a build would; the backend serves them at /THIRD-PARTY-NOTICES.txt and
/SAMPLE-THIRD-PARTY-NOTICES.txt.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
        // After EVERY build (a full build removes the files it did not write itself; a one-application
        // build leaves them): the platform's crates, the wgpu crates, the graphics crate and the
        // animation crates are compiled into the applications' WebAssembly - one notices file for the
        // whole site.
        frontend.WriteBuiltFile(backendDirectory, "THIRD-PARTY-NOTICES.txt",
            PlatformCrates.ReadNotices() + "\n\n\n" + WebGpuCrates.ReadNotices() + "\n\n\n" + GraphicsCrates.ReadNotices() + "\n\n\n" + AnimationCrates.ReadNotices(),
            configuration, cancellationToken);
        // Beside it, the sample's own notices: the model packs, the HDR panorama and the fonts the backend serves.
        frontend.WriteBuiltFile(backendDirectory, "SAMPLE-THIRD-PARTY-NOTICES.txt", File.ReadAllText(Path.Combine(root, "THIRD-PARTY-NOTICES.txt")), configuration, cancellationToken);
```

**Watch for.**
- A full build removes every file in `frontend-built/` it did not write itself;
  a one-application build leaves them. Write the notices after EVERY build, with
  the build's configuration.
- Never write them into `wwwroot/`: they are build output.
- The platform's notices do not cover the add-ins' crates; each bundle's
  `ReadNotices()` must be added.

## Start-up, styling and the page around the canvas

### Set up the platform's clients on the first render

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs; the root component of every CodeBrix.WebPlatform sample frontend

**When you want this.** Any frontend that calls its backend through the
generated client - here to fetch fonts, pictures and documents - before its
first request.

**The shape.** `main` launches the root component; the root component's first
`use_hook` calls the generated `configure_platform`, which the BackendMapper
writes from what the backend declares (its request marker, whether there is a
session to renew). The root then lays out the page shell and picks the page.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST and SignalR clients, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    rsx! {
```

What the generator writes for this backend (generated code, shown for
understanding only):

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/generated/mod.rs
/// The value the backend demands in `X-Requested-With` on every request that changes state
/// (its `[assembly: WireRequestMarker]`).
pub const REQUEST_MARKER: &str = "GraphicsDemo";

/// Sets up the platform's REST and SignalR clients for this backend, in one call. Nothing of the
/// backend needs sign-in, so there is no session to renew. Call it once, on the application's
/// first render (for example in `use_hook`), before any request.
pub fn configure_platform() {
    codebrix_webplatform::configure(PlatformConfig {
        request_marker: Some(REQUEST_MARKER.to_string()),
        ..PlatformConfig::default()
    });
}
```

**Watch for.** The generated function carries the backend's request marker, so
it is written again from the backend on every build: never edit it. In the
graphics frontend the GPU options call (`set_page_gpu_options`) sits beside
it, also on the first render and before the first `WebGpuBoundary` renders -
see "Ask for the page's one WebGPU device with an optional feature" in
BLUEPRINTS-GpuSetupAndSurfaces.md.

### Load the generated Tailwind stylesheet and an unhashed favicon from the root component

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs; CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/tailwind.css

**When you want this.** Every frontend: Tailwind utility classes in the Rust
source, compiled by the platform's frontend build into a fixed path, and a
site icon at a stable address. The browser asks for the site icon before the
WebAssembly has loaded, so the icon cannot depend on a hashed asset name only
the running application knows.

**The shape.** tailwind.css at the frontend's root imports Tailwind and
tells it to scan the Rust sources. The platform's frontend build runs the
packaged Tailwind over it and writes `assets/generated/tailwind.css`. The root
component names that generated stylesheet with `asset!` at the platform's
fixed path, and the favicon (in the frontend's `assets/` folder) with
`with_hash_suffix(false)`, so it is served at
`/<application>/assets/favicon.ico` - the address index.html already links.
It puts both in the document head.

**Code.**

```css
/* From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/tailwind.css */
@import "tailwindcss";
@source "./src/**/*.rs";
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
/// The Tailwind stylesheet the platform's frontend build generates from tailwind.css (build output,
/// at the platform's fixed path assets/generated/tailwind.css).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed
/// path `index.html` also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    dioxus::launch(App);
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
```

**Watch for.**
- Style everything with classes (also the `class` handed to `WebGpuCanvas`);
  the site's Content-Security-Policy refuses inline style attributes.
- `assets/generated/` is build output with its own `.gitignore`; never edit or
  commit the generated stylesheet.

**See also.** "Keep Dioxus.toml to the page title and let the build program
give the base path" for the index.html that links the icon.

### Size and frame a canvas with classes the page passes in

**Also seen in.** every WebGpuCanvas in CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/ (model, lit, sprite, quad, more scenes) and frontends/animation/src/demo/ (page.rs, on_page.rs); CodeBrix.WebPlatform/samples/SoundAndPicture/frontend/src/pages/visualizer.rs; CodeBrix.WebPlatform.PlayTest/samples/ControlGallery/frontend/src/pages/canvas.rs; CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/index.html and CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/index.html for the full-window page around a game canvas (`m-0 h-dvh overflow-hidden`)

**When you want this.** A page with a WebGPU canvas. The canvas component carries no styling
of its own ("the applications pass their Tailwind classes into the canvas and the 'not
available' message", GraphicsDemo MAINTAINER-README), so the page decides its size, frame and
focus ring with ordinary classes - and can draw a frameless, transparent canvas over the
page's own HTML.

**The shape.** On an ordinary page, the canvas gets `aspect-video w-full` (its size follows
the column), `touch-none select-none` (drags reach the canvas instead of scrolling or
selecting) and a ring and a focus outline. Over page content, a positioned parent holds the
page's own background and text, and the canvas is `absolute inset-0` with `transparent: true`;
hiding it swaps in `invisible` so it keeps its size.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    let button = "rounded-md bg-slate-800 px-3 py-1.5 text-sm text-slate-100 ring-1 ring-white/10 hover:bg-slate-700";
    rsx! {
        WebGpuCanvas {
            context: context.clone(),
            layers,
            clock: clock.clone(),
            clear_color: codebrix_webgpu::wgpu::Color { r: 0.003, g: 0.004, b: 0.01, a: 1.0 },
            id: "webgpu-canvas",
            label: "A triangle drawn with WebGPU, with a translucent or solid square over it. Drag to turn the triangle, use the wheel to scale it.",
            class: "aspect-video w-full touch-none select-none rounded-lg ring-1 ring-white/10 focus-visible:outline-2 focus-visible:outline-sky-400",
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_scene.rs
    let canvas_class = if hidden() { "invisible absolute inset-0 block h-full w-full touch-none select-none" } else { "absolute inset-0 block h-full w-full touch-none select-none" };
    rsx! {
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
```

**Watch for.**
- The sample hides the canvas with `invisible` (it keeps its place and size) and keeps the
  element on the page, rather than removing it.
- Every canvas the samples drag carries `touch-none select-none`.
- A full-window game page fixes the page instead (`h-dvh overflow-hidden` on `<body>`), so
  the canvas fills the window and nothing scrolls under the player's input.

**See also.** "Size the canvas host with classes and describe its keys in its
label" in BLUEPRINTS-GpuSetupAndSurfaces.md, and the rest of that file for the
canvas component itself.

### Lay an HTML legend over the canvas without stealing its input

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs; CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs

**When you want this.** Instructions, labels or read-outs sit over the
drawing, in HTML (crisp, accessible, styled with the page's Tailwind), but the
drag and wheel must still reach the canvas beneath.

**The shape.** Wrap the canvas in a `relative` container and put the legend
in an `absolute` element with `pointer-events-none`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/lit_scene.rs
        div { class: "relative",
            WebGpuCanvas {
                context: context.clone(),
                layers,
                clock: clock.clone(),
                clear_color: wgpu::Color { r: 0.05, g: 0.07, b: 0.12, a: 1.0 },
                id: "lit-canvas",
                label: "Lit shapes on a ground plane. Drag to orbit, drag with the right or middle button or with Shift to pan, use the wheel to zoom; on a touch screen, one finger orbits and two fingers pan and pinch to zoom.",
                class: "aspect-video w-full touch-none select-none rounded-lg ring-1 ring-white/10 focus-visible:outline-2 focus-visible:outline-sky-400",
            }
            div { id: "lit-legend", class: "pointer-events-none absolute left-3 top-3 rounded-md bg-slate-950/70 px-3 py-2 text-xs text-slate-200 ring-1 ring-white/10",
                p { class: "font-semibold text-white", "Controls" }
                p { "Drag: orbit (the scene follows the pointer)" }
                p { "Right or middle drag, or Shift + drag: pan" }
                p { "Wheel: zoom (also orthographic)" }
                p { "Touch: one finger orbits, two fingers pan and pinch to zoom" }
                p { "It turns by itself until you drag." }
            }
        }
```

**Watch for.** The canvas's `label` says the same controls for screen-reader
users; the visual legend is decoration for sighted ones.

### Declare a scene's controls as data and render them from one component

**When you want this.** Many scenes each need a few toggles, sliders, choices
and buttons. Declaring them as data keeps every scene's file short and every
control's id predictable for tests.

**The shape.** A `Control` enum (`Toggle`, `Slider`, `Choice`, `Button`), each
with a `key`; a `Settings` value holds one number per key (toggles 0/1,
buttons count presses). Each demo exports a `CONTROLS` slice; the shell
renders it into `settings` (a signal) and the layer reads `settings.peek()`
every frame. Ids are `<slug>-<key>`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
/// One control of a demo; its value is a number in [`Settings`] under `key` (toggles 0 / 1,
/// buttons count their presses).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    /// On or off.
    Toggle { key: &'static str, label: &'static str, default: bool },
    /// A number between `min` and `max`.
    Slider { key: &'static str, label: &'static str, min: f32, max: f32, step: f32, default: f32 },
    /// One of a few named numbers.
    Choice { key: &'static str, label: &'static str, options: &'static [(&'static str, f32)], default: f32 },
    /// A button: the value counts the presses.
    Button { key: &'static str, label: &'static str },
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs
                    Control::Toggle { key, label, .. } => {
                        let on = settings.read().on(key);
                        rsx! {
                            button {
                                key: "{key}",
                                id: "{slug}-{key}",
                                class: if on { "rounded-md bg-sky-700 px-3 py-1.5 text-sm text-white ring-1 ring-sky-300/40" } else { "{button}" },
                                "aria-pressed": "{on}",
                                onclick: move |_| { let value = if settings.peek().on(key) { 0.0 } else { 1.0 }; settings.write().set(key, value); },
                                "{label}: " if on { "on" } else { "off" }
                            }
                        }
                    }
```

A demo declares its own list (from the Lights demo):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/lights.rs
/// The controls.
pub const CONTROLS: &[Control] = &[
    Control::Slider { key: "lamps", label: "Lamps", min: 0.0, max: 40.0, step: 1.0, default: 8.0 },
    Control::Slider { key: "lamp-intensity", label: "Lamp intensity", min: 1.0, max: 20.0, step: 0.5, default: 6.0 },
    Control::Slider { key: "lamp-range", label: "Lamp range (m)", min: 2.0, max: 20.0, step: 0.5, default: 8.0 },
    Control::Toggle { key: "moving", label: "Moving lamps", default: true },
    Control::Toggle { key: "spot", label: "Spotlight", default: true },
    Control::Slider { key: "spot-inner", label: "Spot inner angle", min: 0.0, max: 60.0, step: 1.0, default: 15.0 },
    Control::Slider { key: "spot-outer", label: "Spot outer angle", min: 1.0, max: 80.0, step: 1.0, default: 25.0 },
    Control::Toggle { key: "hand-lamp", label: "Lamp in the archer's hand", default: true },
];
```

**Watch for.** A button's value only ever grows: the layer remembers the last
count it saw and acts when it changes (see "Burst particles where the visitor
clicks on the ground" in BLUEPRINTS-LightingAndEffects.md). Toggles carry
`aria-pressed` for assistive technology.

**See also.** "Give a scene its own controls, legend and read-outs on the page"
for the same idea in the animation frontend.

### Give a scene its own controls, legend and read-outs on the page

**Also seen in.** the feature scenes under CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/ that override `controls`, `apply_settings`, `legend` and `readouts` (fixed_width.rs, session_blend.rs, stroke_sets.rs, water_ripples.rs and others)

**When you want this.** Scenes that need knobs - a blend mode, a slider for a
wipe's progress, a toggle, a button that drops something - and a few live
numbers under the canvas, without each scene writing its own markup.

**The shape.** A scene declares its controls as a `&'static [Control]`
(toggle, slider, choice of named numbers, push button), a legend of short
lines, and read-outs (`Readout { key, label, value }`) after each frame. The
page keeps one `Settings` per scene (every value an `f32` by key, toggles 0 or
1, a button's value counting presses), draws each control with the id
`<scene>-<key>`, and on every change sets the value and calls the scene's
`apply_settings` with the whole set. Read-outs are shown as "label: value", the
value in the element `<scene>-<key>`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/controls.rs
/// One control of a scene; its value is a number in [`Settings`] under `key` (toggles 0 / 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    /// On or off.
    Toggle { key: &'static str, label: &'static str, default: bool },
    /// A number between `min` and `max`.
    Slider { key: &'static str, label: &'static str, min: f32, max: f32, step: f32, default: f32 },
    /// One of a few named numbers.
    Choice { key: &'static str, label: &'static str, options: &'static [(&'static str, f32)], default: f32 },
    /// A push button: its value counts the presses (0 at first), so a scene sees a press as a
    /// change of the value.
    Button { key: &'static str, label: &'static str },
}

impl Control {
    /// The control's key (the id suffix and the name of its value).
    pub fn key(&self) -> &'static str {
        match self {
            Control::Toggle { key, .. } | Control::Slider { key, .. } | Control::Choice { key, .. } | Control::Button { key, .. } => key,
        }
    }

    fn default_value(&self) -> f32 {
        match self {
            Control::Toggle { default, .. } => f32::from(u8::from(*default)),
            Control::Slider { default, .. } | Control::Choice { default, .. } => *default,
            Control::Button { .. } => 0.0,
        }
    }
}

/// The values of a scene's controls, by key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    values: Vec<(&'static str, f32)>,
}

impl Settings {
    /// Every control at its default.
    pub fn from_controls(controls: &[Control]) -> Settings {
        Settings { values: controls.iter().map(|c| (c.key(), c.default_value())).collect() }
    }

    /// The value of `key` (0 for a key no control has).
    pub fn get(&self, key: &str) -> f32 {
        self.values.iter().find(|(k, _)| *k == key).map_or(0.0, |(_, v)| *v)
    }

    /// Whether the toggle `key` is on.
    pub fn on(&self, key: &str) -> bool {
        self.get(key) >= 0.5
    }

    /// Sets the value of `key` (nothing for a key no control has).
    pub fn set(&mut self, key: &str, value: f32) {
        if let Some(entry) = self.values.iter_mut().find(|(k, _)| *k == key) {
            entry.1 = value;
        }
    }
}

/// One read-out line of a scene: shown as "label: value", the value in the element `<scene>-<key>`.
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

/// A number as the page shows it: at most two decimals, no trailing zeros.
pub fn trim(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}
```

The page's side: one settings set per scene, made from the defaults, and a
change handler shared by every control:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let change = {
        let state = state.clone();
        move |key: &'static str, value: f32| {
            let mut s = state.borrow_mut();
            s.settings[current].set(key, value);
            let settings = s.settings[current].clone();
            s.catalog.scenes[current].apply_settings(&settings);
            drop(s);
            revision += 1;
        }
    };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
            if !scene_controls.is_empty() {
                div { id: "scene-controls", class: "flex flex-wrap items-center gap-x-5 gap-y-3",
                    for control in scene_controls.iter().copied() {
                        match control {
                            Control::Toggle { key, label, .. } => {
                                let on = settings_now.on(key);
                                let mut change = change.clone();
                                rsx! {
                                    button {
                                        key: "{scene_name}-{key}",
                                        id: "{scene_name}-{key}",
                                        class: if on { "rounded-md bg-sky-700 px-3 py-1.5 text-sm text-white ring-1 ring-sky-300/40" } else { "{button}" },
                                        "aria-pressed": "{on}",
                                        onclick: move |_| change(key, if on { 0.0 } else { 1.0 }),
                                        "{label}: " if on { "on" } else { "off" }
                                    }
                                }
                            }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
            for readout in v.readouts.iter() {
                p { key: "{scene_name}-{readout.key}",
                    "{readout.label}: " span { id: "{scene_name}-{readout.key}", class: "font-mono text-white", "{readout.value}" }
                }
            }
```

**Watch for.**
- A push button has no on/off value: count the presses, so a scene sees each
  press as a change of the value.
- The page clamps a slider's value to the control's range
  (`change(key, v.clamp(min, max))`) before handing it on.
- The settings live in the shared `Rc<RefCell<...>>`; bump a `revision`
  signal after a change so the panel re-renders with the new value.
- Toggles carry `aria-pressed`, so the state is announced, not only coloured.

### Mark the current item and keep it in view inside its own scroll box

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs (the scene buttons: a `use_effect` on the `scene` signal calls the same `keep_in_view`)

**When you want this.** A long list of buttons in a box that scrolls on its
own, where the item that is current - here the scene being drawn, which changes
by itself as the reel plays - must be marked and scrolled into view, without
scrolling the page or moving the keyboard focus.

**The shape.** The current button gets a filled style and
`aria-current="true"`; the index comes from the layer's own view, so a click,
the keys, the address and the reel moving on all move it. A `use_memo` on the
index and a `use_effect` that reads it call a small web-sys function that
compares the child's and the container's bounding rectangles and sets only the
container's `scrollTop`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    let button = "rounded-md bg-slate-800 px-3 py-1.5 text-sm text-slate-100 ring-1 ring-white/10 hover:bg-slate-700";
    let current_button = "rounded-md bg-sky-300 px-3 py-1.5 text-sm font-semibold text-slate-950 ring-2 ring-white";
    // When the scene on show changes, its button is scrolled into view inside the button box
    // (never the page; the keyboard focus stays where it is).
    let shown_index = use_memo(move || view().index);
    {
        let state = state.clone();
        use_effect(move || {
            let index = shown_index();
            let name = names_at(&state, index);
            keep_in_view("scene-buttons", &format!("scene-{name}"));
        });
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        // THE SCENE BUTTONS: the button of the scene being drawn is filled (a light fill, dark text,
        // a white ring) and carries aria-current="true"; it follows the layer's own scene index
        // (the one that decides what is drawn), so a click, the catalogue moving on by itself, a
        // `?scene=` address, the keys and the previous / next buttons all move it. The rows scroll
        // inside their own box, which keeps the current button in view.
        nav { id: "scene-buttons", class: "flex max-h-44 flex-wrap gap-2 overflow-y-auto rounded-lg p-1 ring-1 ring-white/10", "aria-label": "Scenes",
            for (i, name) in names {
                button {
                    key: "{name}",
                    id: "scene-{name}",
                    class: if i == v.index { "{current_button}" } else { "{button}" },
                    "aria-current": if i == v.index { "true" } else { "false" },
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// Scrolls the element `container_id` (only it: never the page, and the keyboard focus stays
/// where it is) so that its child `child_id` is wholly in view; nothing when it already is.
fn keep_in_view(container_id: &str, child_id: &str) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else { return };
    let (Some(container), Some(child)) = (document.get_element_by_id(container_id), document.get_element_by_id(child_id)) else { return };
    let (outer, inner) = (container.get_bounding_client_rect(), child.get_bounding_client_rect());
    let top = inner.top() - outer.top() + f64::from(container.scroll_top());
    let bottom = top + inner.height();
    let height = f64::from(container.client_height());
    let scroll = f64::from(container.scroll_top());
    if top < scroll {
        container.set_scroll_top(top.floor() as i32);
    } else if bottom > scroll + height {
        container.set_scroll_top((bottom - height).ceil() as i32);
    }
}
```

**Watch for.**
- `Element::scroll_into_view` would scroll the page too; setting the
  container's `scrollTop` keeps the page and the focus where they are.
- The helper needs the web-sys features `Document`, `DomRect`, `Element` and
  `Window`, named in the frontend's Cargo.toml.
- Give the scrolling `nav` an `aria-label` so the list is named.

### Feed the page a signal from the render loop

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/mod.rs (the scenes' read-outs)

**When you want this.** The page around a canvas shows live values - the scene
being drawn, the timecode, the frame number, whether the clock is paused,
counters - that change every frame.

**The shape.** A plain `Clone + PartialEq` struct holds everything the page
shows. The component makes a `Signal` of it; the canvas renderer keeps a copy
of the signal and writes it at the end of each `render`. The markup reads it
with `view()` and re-renders when it changes.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// What the page shows about the running catalogue.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DemoView {
    pub index: usize,
    pub timecode: String,
    pub local: f64,
    pub frame: u64,
    pub overlay: bool,
    pub stats: RenderStats,
    pub errors: Vec<String>,
    pub paused: bool,
    /// The scene's read-outs after the last frame.
    pub readouts: Vec<Readout>,
    /// RenderStats::cpu_ms() smoothed over the last frames (one frame's value is coarse).
    pub cpu_ms_smoothed: f64,
    /// The scene the page stays on ("Stay on this scene"), if any.
    pub hold: Option<usize>,
    /// The interval between animation frames in milliseconds (the page's clock, measurement only),
    /// smoothed over the last frames.
    pub frame_ms_smoothed: f64,
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let (index, local, timecode, readouts, hold) = {
            let state = self.state.borrow();
            let timecode = state.catalog.timeline.format_timecode(state.playback.time());
            (state.index, state.local, timecode, state.readouts.clone(), state.hold)
        };
        let mut view = self.view.write();
        view.index = index;
        view.local = local;
        view.timecode = timecode;
        view.frame = frame.info.number;
        view.overlay = self.overlay.get();
        view.stats = stats;
        view.paused = self.clock.is_paused();
        view.errors.extend(new_errors);
        view.readouts = readouts;
        view.hold = hold;
```

**Watch for.** Read what you need from the shared state into locals and drop
the borrow before taking `self.view.write()`, as the sample does with the tuple
of values: a component re-rendering in between must be able to borrow the
state.

**See also.** "Report per-frame state from a layer to the page through
signals" and "Wrap an AnimationLayer to count GPU errors and frames into
signals" in BLUEPRINTS-GpuSetupAndSurfaces.md.

### Re-render markup that reads shared RefCell state by bumping a revision signal

**When you want this.** State that a canvas layer and the page both use lives
in an `Rc<RefCell<...>>` (a Dioxus signal cannot be borrowed mutably from
inside the render loop as freely), but the page's markup must still re-render
when a click changes it.

**The shape.** The component makes a `u64` signal and reads it once in its
body, which subscribes the component to it. Every handler that changes the
shared state drops its borrow and then adds one to the signal; the component
runs again and reads the new state.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
    // THE SCENE'S OWN PANEL: its legend, controls and read-outs (the feature scenes), its named
    // points, the scene-time scrubber and "Stay on this scene".
    let mut revision = use_signal(|| 0u64);
    let _ = revision();
    let (scene_name, scene_controls, legend, points, settings_now, scene_start) = {
        let s = state.borrow();
        let scene = &s.catalog.scenes[v.index];
        (scene.name(), scene.controls(), scene.legend(), scene.time_points(), s.settings[v.index].clone(), s.catalog.start_of(v.index))
    };
    let current = v.index;
    let field = "rounded-md bg-slate-800 px-2 py-1 text-sm text-slate-100 ring-1 ring-white/10";
    let toggle_hold = {
        let state = state.clone();
        move |_| {
            let mut s = state.borrow_mut();
            s.hold = if s.hold.is_some() { None } else { Some(s.index) };
            drop(s);
            revision += 1;
        }
    };
```

**Watch for.** Drop the `RefCell` borrow (`drop(s)`) before touching the
signal, so a re-render that starts from the signal never meets a live borrow.

**See also.** "Feed the page a signal from the render loop" (the other
direction: the layer writes a signal every frame).

### Hold resources fetched once at start-up where every scene can reach them

**Also seen in.** captions.rs (`set_backend_captions`), lottie_files.rs and lottie_images.rs (the Lottie files and the badge), svg_files.rs (the SVG documents and their fonts), all in CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/

**When you want this.** The page fetches its pictures, caption text and other
resources from the backend once, before any scene is made, and many scenes -
constructed later, by a factory that only takes the font registry - need them.
A thread-local slot per resource lets the start-up code drop a value in and
any scene take a copy out, with no extra constructor parameters and no global
lock.

**The shape.** The module that owns a resource declares a `thread_local!`
`RefCell<Option<T>>` slot, a public setter the page calls after the fetch, and
a getter the scenes call. The getter falls back to a harmless placeholder (a
1 x 1 grey picture, an empty string) so a scene still builds if the resource
was never set. A WebAssembly frontend has one thread, so a thread-local is the
whole application's slot.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/pictures.rs
thread_local! {
    static BACKEND_PICTURE: RefCell<Option<ImageSource>> = const { RefCell::new(None) };
    static BACKEND_PNG_PICTURE: RefCell<Option<ImageSource>> = const { RefCell::new(None) };
    static BACKEND_JPEG_PICTURE: RefCell<Option<ImageSource>> = const { RefCell::new(None) };
}

/// Reads the picture-pixels form (the Animation package's: "CBPX", versions, width, height, RGBA) into a picture.
pub fn from_pixel_form(bytes: &[u8]) -> Result<ImageSource, String> {
    // The Animation package's picture-pixels form (written by PicturePixelsWriter on the backend).
    ImageSource::from_picture_pixels(bytes)
}

/// Keeps the picture the backend decoded (the page sets it before the catalogue is made).
pub fn set_backend_picture(picture: ImageSource) {
    BACKEND_PICTURE.with(|p| *p.borrow_mut() = Some(picture));
}

/// Keeps the picture read from the backend's PNG file (the page sets it before the catalogue is made).
pub fn set_backend_png_picture(picture: ImageSource) {
    BACKEND_PNG_PICTURE.with(|p| *p.borrow_mut() = Some(picture));
}

/// Keeps the picture read from the backend's JPEG file (the page sets it before the catalogue is made).
pub fn set_backend_jpeg_picture(picture: ImageSource) {
    BACKEND_JPEG_PICTURE.with(|p| *p.borrow_mut() = Some(picture));
}

/// The picture read from the backend's JPEG file (a 1 x 1 grey pixel when none was set).
pub fn backend_jpeg_picture() -> ImageSource {
    BACKEND_JPEG_PICTURE.with(|p| p.borrow().clone()).unwrap_or_else(|| ImageSource::from_rgba(&[128, 128, 128, 255], 1, 1).unwrap())
}

/// The picture read from the backend's PNG file (a 1 x 1 grey pixel when none was set).
pub fn backend_png_picture() -> ImageSource {
    BACKEND_PNG_PICTURE.with(|p| p.borrow().clone()).unwrap_or_else(|| ImageSource::from_rgba(&[128, 128, 128, 255], 1, 1).unwrap())
}

/// The picture the backend decoded (a 1 x 1 grey pixel when none was set).
pub fn backend_picture() -> ImageSource {
    BACKEND_PICTURE.with(|p| p.borrow().clone()).unwrap_or_else(|| ImageSource::from_rgba(&[128, 128, 128, 255], 1, 1).unwrap())
}
```

The same shape for a text resource: the SRT file of the captions scene.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/captions.rs
thread_local! {
    static BACKEND_CAPTIONS: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Keeps the SRT text the backend served, for the captions scene.
pub fn set_backend_captions(srt: String) {
    BACKEND_CAPTIONS.with(|c| *c.borrow_mut() = Some(srt));
}

fn backend_captions() -> String {
    BACKEND_CAPTIONS.with(|c| c.borrow().clone()).unwrap_or_default()
}
```

**Watch for.**
- The slots must be filled before the scene catalogue is constructed: the
  scenes read them in their constructors. The page awaits every fetch first,
  then makes the catalogue.
- An `ImageSource` clone is the same picture (the pixels are kept once and
  uploaded to the GPU once), so handing out clones from the getter costs
  nothing extra.

**See also.** "Fetch every resource from the backend once before the first
scene" in BLUEPRINTS-ModelAndAssetDelivery.md; AGENT-README "PICTURES AND
SPRITES".

### Choose between two pages of one frontend from the address, without a router

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs (scenes chosen by ?scene=)

**When you want this.** A frontend with a main page and one or two special
pages that do not need a route enum: a query parameter picks the page, and
plain links switch between them.

**The shape.** A small function reads `window.location.search` through web-sys
(the `Location` and `Window` features in Cargo.toml) and the root component
renders one page or the other. The nav links are ordinary anchors with the
application's base path written out, so following one reloads the page with the
new address.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
        main { class: "mx-auto flex min-h-dvh max-w-[1320px] flex-col gap-4 px-4 py-6",
            header { class: "flex flex-wrap items-baseline justify-between gap-3",
                h1 { id: "page-title", class: "text-2xl font-semibold text-white", "Animation" }
                nav { class: "flex gap-4 text-sm",
                    a { id: "nav-demo", href: "/animation/", class: "text-sky-300 hover:text-sky-200", "The demo scenes" }
                    a { id: "nav-on-the-page", href: "/animation/?scene=on-the-page", class: "text-sky-300 hover:text-sky-200", "On the page" }
                    a { href: "/", class: "text-sky-300 hover:text-sky-200", "All applications" }
                }
            }
            if on_the_page() {
                OnThePage {}
            } else {
                GpuPage {}
            }
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
/// True for the address `?scene=on-the-page`: the page that shows drawing ON THE PAGE (a
/// frameless, transparent canvas over the page's own background) instead of the demo.
fn on_the_page() -> bool {
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    search.trim_start_matches('?').split('&').any(|pair| pair == "scene=on-the-page")
}
```

**Watch for.** The links are full page loads, not client-side navigation: the
GPU request and the font fetches happen again. That suits a page that is chosen
once; a frontend that switches often wants a router.

**See also.** "Start at a scene, a time and a paused clock from the address".

### Start at a scene, a time and a paused clock from the address

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs (?scene=)

**When you want this.** Deep links into an animation - a reviewer opens the
exact frame being discussed, a browser test starts a scene paused at a known
time - such as `/animation/?scene=camera&t=2.5&paused=1`.

**The shape.** A function parses `location.search` for `scene`, `t`, `paused`
and `hold` and returns the catalogue time to start at, whether to start
paused, and which scene to stay on. While the canvas is being set up the page
seeks the clock there and pauses it if asked - before the canvas's first frame,
which then shows that time.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// The start-up choices from the address: ?scene=<name>, &t=<seconds into it>, &paused=1, and
/// &hold=1 (stay on that scene).
fn start_choice(catalog: &SceneCatalog) -> (f64, bool, Option<usize>) {
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    let get = |key: &str| search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix(key).and_then(|v| v.strip_prefix('='))).map(|v| v.to_string());
    let index = get("scene").and_then(|name| catalog.index_of(&name));
    let start = index.map(|i| catalog.start_of(i)).unwrap_or(0.0);
    let offset = get("t").and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    let hold = if get("hold").as_deref() == Some("1") { Some(index.unwrap_or(0)) } else { None };
    (start + offset, get("paused").as_deref() == Some("1"), hold)
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
        let (start, start_paused, hold) = start_choice(&state.borrow().catalog);
        state.borrow_mut().hold = hold;
        clock.seek(start);
        if start_paused {
            clock.pause();
        }
```

**Watch for.**
- A seek may be made before the first frame: the next frame shows the sought
  time on a running or a paused clock, and `elapsed()` returns it at once.
- An unknown scene name falls back to the start; a `t` that does not parse is
  0.
- The address is read once, when the canvas is made; later changes to the
  address need a reload.

## The backend: serving, caching and security

### Keep the build's output out of wwwroot and switch off static web assets

**When you want this.** The platform's build writes the built frontend
applications into the backend project's `frontend-built/` folder, and the
backend serves it beside `wwwroot/`. You want `wwwroot/` to hold only your own
files and a development or test host to serve exactly those two folders.

**The shape.** The backend's project file sets
`StaticWebAssetsEnabled` to false (the SDK's static-web-assets layer would
otherwise add its own view of the files). The Backend package's build targets
carry `frontend-built/` into the build and publish output.
`app.UsePlatformBackend()` reads the manifest the frontend build wrote there and
serves what was built.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/GraphicsDemo.Api.csproj -->
  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>disable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
    <!--
      wwwroot holds ONLY the developer's own page at the site root (index.html, its stylesheet and
      the site icon). The built frontend applications are build output in frontend-built/ beside
      it (written by the build program; it ignores itself in git), which the Backend package serves
      and carries into the build and publish output. The SDK's static-web-assets layer is switched
      off so that a development or test host serves exactly those two folders.
    -->
    <StaticWebAssetsEnabled>false</StaticWebAssetsEnabled>
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Program.cs
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, and the frontend
        // applications. It reads the manifest the frontend build wrote into frontend-built/ (in
        // this project's folder, the content root) and serves what was built: "graphics" below
        // /graphics and "animation" below /animation, and the site's notices files the build
        // program writes beside them. Every application has a name, so "/" answers the
        // developer's own wwwroot/index.html (wwwroot/ holds only the developer's own files).
        // This backend lists no application anywhere. The backend's own API goes after this call.
        app.UsePlatformBackend();

        // The controllers: ModelsController (api/models), the scene description, the model files
        // and the two blobs of the "graphics" application; EnvironmentsController
        // (api/environments), the scene's HDR panorama; and for the "animation" application,
        // FontsController (api/fonts), its fonts; PicturesController (api/pictures), its pictures
```

**Watch for.**
- `frontend-built/` ignores itself in git (it holds its own `.gitignore`), so no
  rule is needed in the repository's `.gitignore`. Commit `wwwroot/` and nothing
  the build writes.
- The backend reads the manifest once, when it starts: restart it after a new
  frontend build.
- Publishing: `dotnet publish backend/GraphicsDemo.Api -c Release -o <folder>`
  carries `frontend-built/` into the published folder; start the published
  backend with that folder as its current directory (its content root)
  (MAINTAINER-README, BUILDING AND RUNNING THE SAMPLE).
- `app.UseRouting()` and the controllers go AFTER `UsePlatformBackend()`.

### Set the strict Content-Security-Policy a WebGPU site needs

**When you want this.** Every platform site sends a Content-Security-Policy. A
site whose frontends draw with WebGPU needs to know whether WebGPU asks for
anything more than WebAssembly does.

**The shape.** The policy is a constant on the backend's `Program`, handed to
`AddPlatformBackend` as `options.ContentSecurityPolicy`. Scripts, styles and
connections come from the site only; `'wasm-unsafe-eval'` lets the browser
compile WebAssembly; `img-src` also allows `data:`. WebGPU needs nothing more:
the frontends call the browser's WebGPU API from their own WebAssembly.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Program.cs
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come
    /// from this site only; <c>'wasm-unsafe-eval'</c> is what lets a browser compile
    /// WebAssembly. WebGPU needs nothing more: the frontends draw through the browser's WebGPU
    /// API from their own WebAssembly, with no script of their own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
```

**Watch for.**
- `style-src 'self'` forbids inline style attributes: the frontends style with
  Tailwind classes, and the page at "/" uses a stylesheet file (see "Put a
  page of your own at the site root when every application has a name").
- The sample's MAINTAINER-README: never loosen it without saying exactly what and
  why.

### Declare the request marker in a declarations file of its own

**Also seen in.** CodeBrix.WebPlatform/samples/WorkSite/backend/WorkSite.Api/WireDeclarations.cs; CodeBrix.WebPlatform/samples/ApplicationSplitter/backend/ApplicationSplitter.Api/WireDeclarations.cs; CodeBrix.WebPlatform/samples/SoundAndPicture/backend/SoundAndPicture.Api/WireDeclarations.cs

**When you want this.** Every platform backend refuses state-changing requests
that do not carry its marker in `X-Requested-With`, and the generated client
must send that exact value.

**The shape.** One assembly attribute in a file with no namespace. The backend
library reads it back, and the build writes it into every frontend
application's generated client - here, both of them.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/WireDeclarations.cs
using CodeBrix.WebPlatform.Core.Mapping;

//What this backend declares about itself for the generated frontend code: the value every
//state-changing request must carry in X-Requested-With. The platform's backend library reads it
//back from here, and the generated client code of every frontend application sends it.
[assembly: WireRequestMarker("GraphicsDemo")]
```

**Watch for.**
- This backend has only GET actions, so the marker is never checked on its
  requests; it is still declared, because the platform's rules ask every
  backend for it.

### Answer an unknown asset name with the standard problem body that says what exists

**When you want this.** A file action is called with a name or path the backend
does not have. The frontend should get the platform's standard error body (so the
generated client turns it into an `ApiError` with a message), and the message
should tell the developer what the valid names are.

**The shape.** Return `new ApiProblemResult(ApiProblems.NotFound(message))` from
the action (namespace `CodeBrix.WebPlatform.Backend.Problems`) and build the
message from the library's own list of names.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/ModelsController.cs
    [HttpGet("{name}.cbmd")]
    [WireFile]
    public IActionResult ModelData(string name)
    {
        ModelBlob blob = library.GetModelBlob(name);
        if (blob == null) return new ApiProblemResult(ApiProblems.NotFound("There is no model built in code named '" + name + "'. The models built in code are " + string.Join(" and ", ModelLibrary.BuiltModelNames) + "; every other model is a file below api/models/files/."));
        Response.Headers.CacheControl = BlobCacheControl;
        return File(blob.Bytes, ModelDataFormat.ContentType, null, new EntityTagHeaderValue(blob.ETag));
    }
```

**Watch for.**
- With `CompressResponses = FileAnswers`, a `[WireFile]` action's error answers
  (its problem bodies) are compressed along with its files.
- On the frontend, `e.message()` of the `ApiError` is what the sample puts into
  its own sentence ("The model 'x' could not be read from the backend: ...").

### Give every served file a strong ETag and let caches revalidate it

**Also seen in.** every controller of `backend/GraphicsDemo.Api/Controllers/` uses `ModelsController.BlobCacheControl`; every file wrapper of `backend/GraphicsDemo.Assets/` computes the same tag.

**When you want this.** The browser should keep a large file (a model, a
panorama, a font) across page loads, but must never show a stale copy after
the backend is rebuilt with a changed file.

**The shape.** Each file wrapper computes a strong ETag once - the quoted
lower-case hex SHA-256 of its bytes. Every file action sets
`Cache-Control: public, no-cache` and returns
`File(bytes, contentType, null, new EntityTagHeaderValue(etag))`. ASP.NET Core's
file result compares If-None-Match itself and answers 304 with no body. On the
frontend, the generated `<name>_bytes` function asks with the fetch cache mode
"no-cache", so the browser keeps the answer and revalidates it.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelFile.cs
    public ModelFile(string path, byte[] bytes, string contentType)
    {
        ArgumentNullException.ThrowIfNull(path);
        ArgumentNullException.ThrowIfNull(bytes);
        ArgumentNullException.ThrowIfNull(contentType);
        Path = path;
        Bytes = bytes;
        ContentType = contentType;
        ETag = "\"" + Convert.ToHexStringLower(SHA256.HashData(bytes)) + "\"";
    }
```

The one caching value, shared by every controller:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/ModelsController.cs
    /// <summary>
    /// The caching of every file answer of this backend (the model files and blobs, and the other controllers' files):
    /// any cache may keep it, but must ask again before each use ("no-cache"), so a rebuilt backend is never answered
    /// from a stale copy. Asking again costs one request answered 304 with no body, because every file carries a
    /// strong ETag.
    /// </summary>
    public const string BlobCacheControl = "public, no-cache";
```

An action that uses it:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/EnvironmentsController.cs
    /// <summary>The Poly Haven "Small Cathedral" panorama (1024 x 512 Radiance .hdr, CC0).</summary>
    /// <returns>The file (image/vnd.radiance), or 304 when the caller's copy is current.</returns>
    [HttpGet("small-cathedral.hdr")]
    [WireFile]
    public IActionResult SmallCathedral()
    {
        EnvironmentFile file = library.SmallCathedral;
        Response.Headers.CacheControl = ModelsController.BlobCacheControl;
        return File(file.Bytes, EnvironmentLibrary.RadianceContentType, null, new EntityTagHeaderValue(file.ETag));
    }
```

What the frontend relies on across a reload, as the page cache's module comment
explains:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_cache.rs
//! What the page keeps of what it fetched from the backend, for the life of the page: the bytes
//! of each model file, model-data blob and panorama, and the Viewer's scene description. A scene that is
//! selected again takes them from here and asks the backend for nothing; a failed request is not
//! kept, so the next visit asks again.
//!
//! This is the application's own memory (a page that never switches scenes would need none).
//! Across a page RELOAD the browser's HTTP cache takes over: the platform's client reads a file
//! answer as bytes with the fetch cache mode "no-cache", so the browser KEEPS the answer and
//! REVALIDATES it with the backend on the next request (sending the ETag back); the backend
//! answers 304 with no body while the file is unchanged, and the browser hands over the bytes it
//! kept (see the sample's MAINTAINER-README).
```

**Watch for.**
- "no-cache" does not mean "do not store": a cache may keep the answer but must
  ask before each use. That is what keeps a rebuilt backend from being answered
  from a stale copy while an unchanged file still costs only a 304.
- An action that answers one user's private data should answer
  `Cache-Control: no-store` instead (the platform's AGENT-README, [WireFile]).
- The second argument of `File(...)` after the content type is the last-modified
  time; the sample passes null and relies on the ETag alone.
- The platform's own `FileSourceFile.ETagFromContent` makes a strong tag from the
  first 128 bits of the SHA-256; the sample's wrappers use the whole hash. Either
  is a strong tag; what matters is that it changes when the bytes do.

**See also.** "Keep what the page fetched for the life of the page" in
BLUEPRINTS-ModelAndAssetDelivery.md for what the frontend adds within one page
load.

### Compress the backend's file answers when they are public assets

**Also seen in.** CodeBrix.WebPlatform.WebGpu/AGENT-README.txt (MODEL DATA recommends the same setting for model data blobs)

**When you want this.** Your `[WireFile]` actions send large files that compress
well - glTF binaries, uncompressed pixel buffers, .hdr panoramas, fonts, SVG and
JSON - and none of them holds a user's data.

**The shape.** One option in the platform's services call:
`options.CompressResponses = ResponseCompression.FileAnswers`. The platform then
compresses, as they are sent, the answers of `[WireFile]` actions whose content
type is JSON or in `PlatformBackendOptions.CompressedFileTypes` (their JSON
error bodies included).
Nothing else changes: other actions are not compressed, and the built frontend
files are compressed once at build time anyway.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Program.cs
        // The platform's backend library, first call: the standard error bodies for requests
        // that cannot be read, and the options of everything the second call sets up.
        // CompressResponses: the model files and blobs, the panoramas, the fonts, the pictures, the
        // caption files, the SVG documents and the Lottie files ([WireFile] actions) are public
        // assets that hold no user's data, so they are compressed as they are sent (the kinds in
        // PlatformBackendOptions.CompressedFileTypes, glTF and .glb among them; PNG and JPEG are not).
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
```

**Watch for.**
- The setting is off by default for a reason: compressing an answer that holds a
  secret together with text an attacker controls can leak the secret (the
  platform's AGENT-README, COMPRESSION, THE RISK). The comment in Program.cs
  records why it is safe here: public assets, no user's data.
- The default `CompressedFileTypes` hold `text/*`, `*/*+xml` (SVG among
  them), `application/octet-stream`, WebAssembly, JavaScript, XML, YAML and
  TOML, the TrueType and OpenType font types, `image/vnd.radiance` and
  `model/gltf-binary`. JSON is not in the set: a `[WireFile]` answer of any
  JSON type (a `.gltf` file, a Lottie file) is compressed regardless. PNG and
  JPEG are not in it and go out as they are. Add a type of your own with
  `options.CompressedFileTypes.Add(...)`.
- Do not add ASP.NET Core's `AddResponseCompression` / `UseResponseCompression`
  as well: `UsePlatformBackend` sets that middleware up itself.
- A `[WireFile(CanSeek = true)]` action's answers are never compressed.

### Record every third-party asset pack in a notices file of the application's own

**When you want this.** The backend serves model packs, a panorama and fonts made
by others. Each needs its source, licence and file list recorded, and its
licence file kept beside it.

**The shape.** A plain-text THIRD-PARTY-NOTICES.txt at the application's root:
an opening paragraph saying what the file covers, then one entry per pack with
What, Licence (with the path of the licence file beside the pack), Files and,
where it applies, where the files were copied from. The pack's licence file is
embedded with it but never served (the library's allow list), and the build
program publishes a copy of this file with the site.

**Code.**

From `CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/THIRD-PARTY-NOTICES.txt`:

```text
--------------------------------------------------------------------------------
Cube Pets - created and distributed by Kenney (www.kenney.nl)
--------------------------------------------------------------------------------

  What:     low-poly animal characters with animations.
  Licence:  CC0 1.0 Universal.
            backend/GraphicsDemo.Assets/Models/cube-pets/LICENSE-Kenney-cube-pets.txt
  Files:    backend/GraphicsDemo.Assets/Models/cube-pets/: animal-bunny,
            animal-cat, animal-cow, animal-dog, animal-fox, animal-panda,
            animal-penguin, animal-pig (.glb) and Textures/colormap.png (also
            decoded by the backend and shown as a picture by the "animation"
            application's "images" scene, and served there as the PNG file
            itself, which the animation crate decodes in the browser).
```

**Watch for.**
- The sample's MAINTAINER-README says the repository's maintainer tool checks
  that the file names every pack of `Models/`, `Environments/` and `Fonts/`, its
  licence file and its files; a pack that is the owner's own work needs neither
  an entry nor a licence file.
- Fonts under the SIL Open Font License sit beside their original OFL.txt and
  are allowed in samples and tests only, never in a package.
- The packages the application references bring their own notices and are not
  listed here.

## Two frontends behind one backend

### Declare two named frontend applications that share one backend

**Also seen in.** `CodeBrix.WebPlatform/samples/ApplicationSplitter` (three applications).

**When you want this.** Two frontends with different purposes - here a 3D
graphics viewer and a 2D animation catalogue - should be separate WebAssembly
applications (each its own crate, size and pages) but share one backend, one API,
one generated client and one build.

**The shape.** The build program is the ONE place the names exist: it adds a
`FrontendApplicationOptions` per application, each with a name and its own crate
folder. The backend names no application: `UsePlatformBackend()` reads the
manifest the build wrote and serves "graphics" below /graphics and "animation"
below /animation. Neither Dioxus.toml sets a base path; the build gives dx the
name. The generated client is written into both frontends, so both can call any
action - the animation application calls the models API too, for one scene.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    /// <summary>
    /// The sample's frontend applications. Both have a name, so nothing of the platform's is at
    /// the site root: "/" answers the backend's own wwwroot/index.html, which links to them.
    /// "graphics" is served below /graphics and "animation" below /animation; neither is built
    /// with bundle splitting.
    /// </summary>
    /// <param name="root">The sample's folder.</param>
    /// <param name="output">Where progress is written.</param>
    /// <returns>The options for the platform's FrontendBuilder.</returns>
    public static PlatformFrontendOptions CreateOptions(string root, TextWriter output)
    {
        var options = new PlatformFrontendOptions
        {
            BackendProjectPath = BackendProject(root),
            CrateMode = CrateMode.PlatformCratesOnly,
            // `serve` builds with the frontends' devtools feature (dioxus/devtools: hot reload);
            // build and run never enable it.
            ServeFeatures = { DevToolsFeature },
            Output = output,
        };
        options.Applications.Add(new FrontendApplicationOptions { Name = "graphics", FrontendDirectory = Path.Combine(root, "frontends", "graphics"), WasmSplit = false });
        options.Applications.Add(new FrontendApplicationOptions { Name = "animation", FrontendDirectory = Path.Combine(root, "frontends", "animation"), WasmSplit = false });
        return options;
    }
```

```toml
# From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Dioxus.toml
# Settings for `dx` (the Dioxus build tool). Only the page title is set here (it fills
# `{app_title}` in index.html). The application's base path is NOT set here: the build program
# gives dx the application's name, so the name is written in one place only.
[application]
name = "graphicsdemo-graphics"

[web.app]
title = "Graphics"
```

The backend's side is the pipeline call alone (shown in "Keep the build's
output out of wwwroot and switch off static web assets").

**Watch for.**
- Names are lowercase letters, digits and hyphens; "api" and "assets" are the
  platform's, and "app" is the default application's internal name (the
  platform's AGENT-README, SEVERAL FRONTEND APPLICATIONS).
- With every application named, "/" is yours (see "Put a page of your own at
  the site root when every application has a name").
- `WasmSplit = false` per application: neither is built with bundle splitting.
- The crates are shared too: the MAINTAINER-README notes that the vendor folder
  with the platform's and the bundles' crates is written into the first
  application's folder (`frontends/graphics/platform/vendor`), and the animation
  application builds from there.
- Each application has its own `Cargo.toml` and its own committed `Cargo.lock`.

### Put a page of your own at the site root when every application has a name

**When you want this.** Your site has several frontend applications, each served
below its own name, and "/" should be a landing page that links to them (and to
the site's notices) without being a frontend application itself.

**The shape.** When every application has a name, nothing of the platform's is
at "/": the backend answers the developer's own `wwwroot/index.html`. It is
plain HTML with a stylesheet file beside it - no script, no inline style, as the
site's policy demands. Links to the applications are plain anchors (moving
between applications is a full page load).

**Code.**

```html
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/wwwroot/index.html -->
<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="UTF-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <title>GraphicsDemo</title>
        <!-- The site's own page at "/": plain HTML and a stylesheet file (the Content-Security-Policy allows no inline style and no script). -->
        <link rel="icon" type="image/x-icon" href="/favicon.ico">
        <link rel="stylesheet" href="/site.css">
    </head>
    <body>
        <main>
            <h1 id="page-title">GraphicsDemo</h1>
            <p>Two WebGPU applications of one CodeBrix.WebPlatform site. Each one needs a browser with WebGPU.</p>
            <ul class="apps">
                <li>
                    <a id="link-graphics" href="/graphics">Graphics</a>
                    <span>The model viewer's complete scene - animals walking and dancing round a chest, a bird circling overhead - with image-based lighting, a sky and high-dynamic-range tone mapping, and more WebGPU scenes on buttons (among them a skinned character and a morph-target shape).</span>
                </li>
                <li>
                    <a id="link-animation" href="/animation">Animation</a>
                    <span>The animation demo scenes: easing curves, colour ramps, gradients, text, fades, keyframe tracks, transforms, a camera, layout, paths drawn on, followed and morphed, and a sheet of shapes, strokes, gradients, blends and clips, on one clock; and an animation drawn on the page itself.</span>
                </li>
            </ul>
            <p class="small"><a id="link-notices" href="/THIRD-PARTY-NOTICES.txt">Third-party notices</a> (what the applications compile in) and <a id="link-sample-notices" href="/SAMPLE-THIRD-PARTY-NOTICES.txt">the sample's notices</a> (the models, the HDR panorama and the fonts the backend serves)</p>
        </main>
    </body>
</html>
```

```css
/* From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/wwwroot/site.css */
/* The stylesheet of the site's own page at "/" (index.html beside this file). */
:root {
    color-scheme: light dark;
    --page: #f8fafc;
    --text: #0f172a;
    --muted: #475569;
    --card: #ffffff;
    --line: #e2e8f0;
    --accent: #4f46e5;
}

@media (prefers-color-scheme: dark) {
    :root {
        --page: #0f172a;
        --text: #e2e8f0;
        --muted: #94a3b8;
        --card: #1e293b;
        --line: #334155;
        --accent: #a5b4fc;
    }
}
```

**Watch for.**
- The build never writes into `wwwroot/`; the notices files the page links to
  are written by the build program into `frontend-built/` and served at the
  site root from there (see "Write the site's notices files after every
  build").
- `color-scheme: light dark` with a `prefers-color-scheme` block gives the page
  both schemes with no script.
- The element ids (`page-title`, `link-graphics`, ...) are there for the
  sample's browser check.
- A `wwwroot/` file at the same address as a built file is hidden by default
  (`FilePrecedence` is `BuiltFrontendWins`).

### Build one frontend application of several and leave the others in place

**When you want this.** You changed one of several frontends and want to rebuild
only that one, keeping the other's built output (and the manifest naming both).

**The shape.** `PlatformFrontend.BuildAsync` has an overload that takes an
application name. The build program reads an optional name after the command
and picks the overload; `serve` always takes a name, because `dx serve` runs one
application with hot reload.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    private static async Task BuildAsync(PlatformFrontend frontend, string root, string name, FrontendConfiguration configuration, CancellationToken cancellationToken)
    {
        await MaterializeAsync(frontend, cancellationToken);
        var backendDirectory = Path.GetDirectoryName(BackendProject(root));
        var built = name == null
            ? await frontend.BuildAsync(configuration, backendDirectory, cancellationToken)
            : await frontend.BuildAsync(name, configuration, backendDirectory, cancellationToken);
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    /// <summary>The application name after the command, if there is one (options start with '-').</summary>
    private static string Name(string[] args) => args.Skip(1).FirstOrDefault(a => !a.StartsWith('-'));
```

**Watch for.**
- A one-application build replaces only that application's folder in
  `frontend-built/`; a full build removes every file it did not write itself,
  the build program's own files included - hence writing those after every
  build.
- Restart the backend afterwards; it reads the manifest at start-up.

### Work on one application of a split site

**Also seen in.** CodeBrix.WebPlatform/samples/ApplicationSplitter/build/ApplicationSplitter.BuildFrontend/Program.cs (`serve [name]`: no name serves the root application)

**When you want this.** You are changing the pages of one application and do
not want to build, wait for or serve the others.

**The shape.** Three commands of the build program, each taking an
application's name: `serve <name>` for dx's development server with hot
reload, `build <name> [--debug]` to rebuild only that application into
`frontend-built/`, and the backend started on its own to serve the last
build. The other applications' built output stays where it is.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
    private const string Usage = """
        Usage: dotnet run --project build/GraphicsDemo.BuildFrontend -- <command>

          check            say what this machine has and what it lacks for a build
          generate         write the generated client code, the shared crate and the crates
                           (the platform's and the bundles') into the two frontends (after
                           this, plain cargo works there)
          build [name] [--debug]
                           generate, then build the two frontends into the backend project's
                           frontend-built folder; with a name (graphics or animation) only that
                           one, leaving the other's output in place
          run [--debug]    build, then start the backend (http://localhost:5220/)
          serve <name>     generate, then run `dx serve` (hot reload) for one application:
                           graphics or animation
        """;
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/Program.cs
                case "serve":
                    await MaterializeAsync(frontend, stop.Token);
                    return await frontend.ServeAsync(Name(args), stop.Token);
```

For `serve`, an application that calls the API needs dx to pass `/api` to a
running backend; ApplicationSplitter gives that to sales only:

```toml
# From CodeBrix.WebPlatform/samples/ApplicationSplitter/frontends/sales/Dioxus.toml
# For `serve sales` only (dx's development server, http://localhost:8080/sales): dx passes every
# request below /api - the REST calls and the clock hub - on to the backend, which must be running
# at this address (the port `run` uses). A build ignores this. For the hub to connect through the
# proxy, the backend accepts the dx server's origin in Development (backend Program.cs).
[[web.proxy]]
backend = "http://localhost:5210/api"
```

**Watch for.**
- `serve` never splits and never compresses: to see a split application's
  pieces, or the sizes that ship, use `build <name>`.
- Build one application in Debug, unsplit, while working on it
  (AGENT-README.txt, PERFORMANCE TIPS); a split application is shrunk by
  wasm-opt even in Debug.
- Restart the backend after any build: it reads the manifest once.
- The hub answers 403 through the proxy unless the backend lists the dx
  server's origin in Development ("Accept the dev server's origin for hubs in
  Development only" in the CodeBrix.WebPlatform blueprints).
- `serve` with no name serves the root application; with every application
  named (GraphicsDemo), a name is required unless there is exactly one.
- Hot reload needs the frontend's `devtools` feature switched on for serve:
  the build program names it in `ServeFeatures` (see "Declare two named
  frontend applications that share one backend").

**See also.** AGENT-README.txt, STEP 3 (BUILDING ONE APPLICATION, ServeAsync,
THE DEV SERVER AND THE BACKEND); "Build one frontend application of several
and leave the others in place"; in the CodeBrix.WebPlatform blueprints, "Serve
one application of several with hot reload" and "Pass /api from the dx
development server to the backend".

### Decide where to cut: one application per kind of visitor and per set of add-in crates

**Also seen in.** CodeBrix.WebPlatform/samples/ApplicationSplitter (cut by visitor: a landing site, a sales application, an admin console)

**When you want this.** One frontend application has grown to serve
visitors who never meet: a public landing page, a working application, an
administration console - or pages that draw with one heavy add-in and pages
that draw with another. Everything compiled into an application is in its
WebAssembly, and every visitor to it downloads that file. Cutting the site
into several frontend applications behind the one backend means each
visitor downloads only the application they open.

**The shape.** Each frontend application is a separate Dioxus crate with its
own Cargo.toml, so what an application downloads is decided by what ITS
Cargo.toml names and what its code uses. Two cuts show in the samples:
ApplicationSplitter cuts by audience (home at `/`, sales at `/sales`,
admin at `/admin`); GraphicsDemo cuts by add-in crate (graphics names the
graphics crate, animation names the animation crate). The build program
registers every crate bundle once for the whole site; each application
compiles only the crates it names.

**Code.**

The graphics application names the WebGpu crate and the graphics crate, and
leaves out the router (it picks its scenes with a signal and the address's
query):

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Cargo.toml
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "document", "mounted", "asset"] }
# ...
# The WebGPU context, the canvas host with its layers and clock, and the maths, from the
# CodeBrix.WebPlatform.WebGpu package's crate bundle (the build program registers it). It
# re-exports wgpu (WebGPU in the browser only, no WebGL) and glam, so the application names
# neither itself.
codebrix-webgpu = "..."
# The graphics library - the GraphicsContext, resources, pipelines and frames of
# CodeBrix.WebGpu.Graphics - from the CodeBrix.WebPlatform.WebGpu.Graphics package's crate bundle
# (the build program registers it, and with it the WebGpu package's bundle it builds on). The
# application uses its glTF loader (GltfDocument, GltfModelSet), end_opaque / end_blended, panning
# (set_viewport), lights, shadows, culling, effects, multisampling (CanvasFrameTarget) and level
# of detail.
codebrix-webgpu-graphics = "..."
```

The animation application names the animation crate, and the graphics crate
too - for one scene only, which is the price of that scene:

```toml
# Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/Cargo.toml
# The WebGPU context, the canvas host with its layers and clock, and the maths, from the
# CodeBrix.WebPlatform.WebGpu package's crate bundle. It re-exports wgpu and glam.
codebrix-webgpu = "..."
# The animation library - the drawing session, shapes, text, gradient fills, fades, pictures, sprites,
# masks, effects, easing, colour ramps, timelines and the 2D renderer - from the CodeBrix.WebPlatform.WebGpu.Animation package's
# crate bundle.
codebrix-webgpu-animation = "..."
# The graphics library, for ONE scene ("live-pickup"): a 3D scene drawn into a texture the stroke
# set picks its colours from. The application puts the two crates together; neither crate names
# the other. The build program registers its bundle for both frontends.
codebrix-webgpu-graphics = "..."
```

The versions are elided here; each frontend's own Cargo.toml is the source of
truth.

**Watch for.**
- Write down, per application, who opens it and which add-in crates it needs.
  An add-in crate that only one group of pages uses is the strongest reason
  to cut: in a separate application, nobody else downloads it.
- One page that needs another application's heavy crate brings that crate
  into its whole application (the animation application above). Either
  accept it, move the page to the application that already carries the
  crate, or keep the crate behind one lazily loaded piece in a split
  application (AGENT-README.txt, CODE SPLITTING: "code reached through a
  single piece is not shared, so it stays in that piece").
- GraphicsDemo's rule is that only an APPLICATION puts two add-in crates
  together; the crates never name each other (its MAINTAINER-README, THE
  RULES).
- Registering a crate bundle in the build program costs an application
  nothing by itself: it only puts the crates in the one vendor folder. See
  "Register the WebGpu add-ins' crate bundles in the build program before
  materializing".
- Each crate names only the web-sys features its own code uses (the
  AGENT-README, THE SHARED RUST CRATE); the same discipline applies to the
  dioxus features (the GraphicsDemo applications have no `router`, the
  ApplicationSplitter ones do).

**See also.** AGENT-README.txt, SEVERAL FRONTEND APPLICATIONS and CRATE
BUNDLES; "Weigh what a split saves against what it costs" in the
CodeBrix.WebPlatform blueprints.

### Plan the site's addresses: a root application or a page of your own at /

**When you want this.** You are laying out the addresses of a split site:
what answers at `/`, at `/<name>/...`, at an address that belongs to no
application, and at `/api`.

**The shape.** With a DEFAULT application (no name), it answers `/` and
every address that is not a file, not below a named application and not
below `/api` - so a mistyped address anywhere reaches its not-found page.
With EVERY application named, `/` answers the developer's own
`wwwroot/index.html` (or 404), and any address outside every application is
404: there is no site-wide fallback. The backend's code names nothing either
way.

**Code.**

ApplicationSplitter has a root application (the first entry, no name);
GraphicsDemo has none, and its backend says what that means:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Program.cs
        // Second call: the security headers, the request-marker check, and the frontend
        // applications. It reads the manifest the frontend build wrote into frontend-built/ (in
        // this project's folder, the content root) and serves what was built: "graphics" below
        // /graphics and "animation" below /animation, and the site's notices files the build
        // program writes beside them. Every application has a name, so "/" answers the
        // developer's own wwwroot/index.html (wwwroot/ holds only the developer's own files).
        // This backend lists no application anywhere. The backend's own API goes after this call.
        app.UsePlatformBackend();
```

Inside a named application the router sees the address after the name, so
its not-found page puts the name back when it shows the address; the root
application's shows it as it is (`"{segments.display()}"` in
`frontends/home/src/pages/not_found.rs`):

```rust
// From CodeBrix.WebPlatform/samples/ApplicationSplitter/frontends/sales/src/pages/not_found.rs
                code { class: "rounded bg-gray-100 px-1.5 py-0.5 text-sm text-gray-800", "/sales{segments.display()}" }
```

The addresses of a split site, from the AGENT-README's serving table:

| Address | With a root application | With every application named |
|---|---|---|
| `/` | the root application | `wwwroot/index.html`, else 404 |
| `/<name>`, `/<name>/...` | that application's `index.html` (not a file) | the same |
| `/typo/elsewhere` | the root application (its not-found route) | 404 |
| a file address (`/x/y.js`) | the file, else 404 | the same |
| below `/api` | the API; never an `index.html` (404 with the problem body) | the same |
| `/THIRD-PARTY-NOTICES.txt` | a file the build program wrote into `frontend-built/` | the same |

**Watch for.**
- Choose a root application when the landing page is itself interactive
  (ApplicationSplitter's home has its own routes and a form). Choose a page of
  your own when `/` is a plain directory of the applications (GraphicsDemo's
  page is HTML and a stylesheet, with no WebAssembly at all - the cheapest
  possible first visit).
- A root application's built site may not hold an entry named like another
  application (a folder `sales` beside an application `sales`): the build
  refuses it.
- POST, PUT and DELETE to a frontend address answer 405; only GET and HEAD
  fall back.
- A `wwwroot/` file at the same address as a built file is hidden by default
  (`FilePrecedence` is `BuiltFrontendWins`).

**See also.** AGENT-README.txt, SEVERAL FRONTEND APPLICATIONS and BACKEND:
HOW THE FRONTEND APPLICATIONS ARE SERVED; "Put a page of your own at the site
root when every application has a name"; in the CodeBrix.WebPlatform
blueprints, "Give the root application a landing page that opens the
others".

### Share components of your own between applications through a path crate

**When you want this.** Two or more applications should show the same
header, palette, icons or page parts, and you do not want copies drifting
apart.

**The shape.** The AGENT-README documents a LOCAL PATH CRATE of the
application's own beside the frontends (`frontends/shared/`, with its own
Cargo.toml and `src/`), which each frontend names in its Cargo.toml as
`shared = { path = "../shared" }`. No sample shows it: ApplicationSplitter's
rule is that its three applications share no code (each has its own
`PageTitle`, `Icon` and clock pill, on purpose), and the two GraphicsDemo
applications share none either. What the samples do show is the two places
such a crate plugs in.

**Code.**

A frontend names the platform's shared crate BY PATH, to its own copy:

```toml
# From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/Cargo.toml
# The platform's shared crate (the one set-up call, REST transport, SignalR client), written
# into `platform/` by the build program; the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
```

A path crate of your own must name it BY NAME instead, with any version
(`codebrix-webplatform = "*"`): the cargo configuration the build writes into
each frontend patches that name to the frontend's own copy, so the shared
crate and the frontend use one set of types (`dates::Date`, `ApiError`, the
hub types). The CodeBrix.WebPlatform blueprints show that patch, in "Share one
vendor folder of crates between all frontend applications".

Each frontend's Tailwind input names only its own sources:

```css
/* From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/tailwind.css */
@import "tailwindcss";
@source "./src/**/*.rs";
```

A frontend that uses a shared crate adds a line for it, `@source
"../shared/src";` (the path relative to tailwind.css), because Tailwind does
not see class names outside the frontend folder.

**Watch for.** (from the AGENT-README, SHARING RUST CODE BETWEEN FRONTENDS)
- It works in the default crate mode only if the shared crate's own
  dependencies are all in the vendored set (the platform's crates and the
  registered bundles'); name them as the frontends do, at the platform's
  versions. Anything else is cargo's "no matching package" - the moment for
  `CrateMode.ApplicationAddsCrates`.
- `cargo` run in the shared crate's own folder has no such configuration;
  check it through a frontend.
- It is the developer's folder: the build writes nothing into it. Commit it.
- In a split application, shared-crate code that several pieces use goes once
  into a shared chunk; in several applications, it is compiled into each
  one that uses it.

**See also.** AGENT-README.txt, SHARING RUST CODE BETWEEN FRONTENDS and
FRONTENDBUILDER API REFERENCE: THE SHARED RUST CRATE.

### Serve fonts and other shared files once, from the backend, for every application

**When you want this.** Several applications use the same fonts (or models,
pictures, documents). Putting them in each frontend's `assets/` would ship
one copy per application, each at its own address.

**The shape.** A font in a frontend's assets folder is served below that
application (`/assets/fonts/...` for the root application,
`/<name>/assets/fonts/...` for a named one). A font served by a backend
action is at one `/api` address that every application shares. GraphicsDemo
serves its fonts, models and pictures from the backend; the animation
application fetches the fonts it draws with by file name through the
generated client.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
/// The fonts the demo draws with, by the backend's name for them (the font file's name in lower
/// case), with a name for messages: Roboto FIRST, so it is the registry's default (the font
/// the scenes are laid out for), then Open Sans (the missing-characters scene and the SVG text).
const FONT_FILES: [(&str, &str); 2] = [("roboto-regular.ttf", "Roboto"), ("opensans-regular.ttf", "Open Sans")];

/// Fetches the demo's fonts from the backend once (the generated `font_file_bytes` call),
/// registers them in FONT_FILES' order - and its decoded picture, then shows the demo.
async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        set_svg_font(bytes.clone());
        registry.register_font(bytes, None)?;
    }
```

**Watch for.**
- Here the bytes are handed to a drawing library. For text the BROWSER draws,
  the AGENT-README's FONTS section gives the backend file action as the
  alternative to the assets folder: an `@font-face` url naming the action's
  address (`/api/fonts/roboto.ttf`), the action's own answer deciding its
  Cache-Control.
- An `@font-face` url for a font in a named application's assets must be
  absolute and carry the name (`/sales/assets/fonts/...`).
- Keep the font's licence file beside it wherever it goes, and record it in
  the site's own notices (GraphicsDemo serves a second notices file for what
  its backend carries).
**See also.** AGENT-README.txt, FONTS; "Serve fonts by file name so a new font
needs no code" in BLUEPRINTS-ModelAndAssetDelivery.md for the backend side.

### Decide where state that several applications need lives

**Also seen in.** CodeBrix.WebPlatform/samples/ApplicationSplitter/backend/ApplicationSplitter.Api/Controllers/AdminController.cs (accounts kept on the backend)

**When you want this.** Something one application changes must be seen by
another, or something one application fetched should not be fetched again
after the visitor moves on.

**The shape.** Three places, by lifetime. MEMORY of the page (signals, a
page cache) lives until the next full page load - so it never crosses into
another application. The ADDRESS carries a small start state across (see
"Link into another application and hand it what to open in the address").
The BACKEND holds everything that must be shared; each application reads it
through the same generated client. Between the two, the browser's HTTP cache
keeps file answers of the API across page loads.

**Code.**

GraphicsDemo's page cache says what lasts how long:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_cache.rs
//! What the page keeps of what it fetched from the backend, for the life of the page: the bytes
//! of each model file, model-data blob and panorama, and the Viewer's scene description. A scene that is
//! selected again takes them from here and asks the backend for nothing; a failed request is not
//! kept, so the next visit asks again.
//!
//! This is the application's own memory (a page that never switches scenes would need none).
//! Across a page RELOAD the browser's HTTP cache takes over: the platform's client reads a file
//! answer as bytes with the fetch cache mode "no-cache", so the browser KEEPS the answer and
//! REVALIDATES it with the backend on the next request (sending the ETag back); the backend
//! answers 304 with no body while the file is unchanged, and the browser hands over the bytes it
//! kept (see the sample's MAINTAINER-README).
```

ApplicationSplitter keeps the data its admin application changes on the
backend, behind one API every application can call:

```csharp
// From CodeBrix.WebPlatform/samples/ApplicationSplitter/backend/ApplicationSplitter.Api/Controllers/AdminController.cs
/// <summary>Made-up user accounts for the admin application. They live in memory and start anew with the backend.</summary>
[ApiController]
[AllowAnonymous]
[Route("api/admin")]
public sealed class AdminController : ControllerBase
{
    private static readonly object Gate = new object();

    private static readonly List<TeamMember> Members = new List<TeamMember>
    {
        new TeamMember { Id = 1, Name = "Avery Chen", Email = "avery.chen@example.com", Role = "Owner", Enabled = true },
        new TeamMember { Id = 2, Name = "Jordan Blake", Email = "jordan.blake@example.com", Role = "Administrator", Enabled = true },
        new TeamMember { Id = 3, Name = "Priya Raman", Email = "priya.raman@example.com", Role = "Sales", Enabled = true },
        new TeamMember { Id = 4, Name = "Mateo Alvarez", Email = "mateo.alvarez@example.com", Role = "Sales", Enabled = false },
        new TeamMember { Id = 5, Name = "Sofia Lindqvist", Email = "sofia.lindqvist@example.com", Role = "Support", Enabled = true },
    };
```

**Watch for.**
- Do not design two applications that pass a large in-memory result to each
  other: the move between them is a page load, and the second one fetches
  again. Put it behind an action.
- A file answer the API serves with "no-cache" and a strong ETag is kept by
  the browser and revalidated with a 304 on the next request, from whichever
  application asks - GraphicsDemo's animation application fetches model
  files from the same API the graphics application uses (see "Give every
  served file a strong ETag and let caches revalidate it").
- The sample's in-memory list starts anew with the backend; a real site
  keeps such state in its data layer (see the backend data recipes in the
  CodeBrix.WebPlatform blueprints).

**See also.** "Keep what the page fetched for the life of the page" in
BLUEPRINTS-ModelAndAssetDelivery.md.

### Link into another application and hand it what to open in the address

**Also seen in.** CodeBrix.WebPlatform/samples/ApplicationSplitter/frontends/*/src/layout.rs ("All applications" back to `/`); CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs (the same link in the header and in the no-WebGPU panel)

**When you want this.** A link should open another application of the site
at a particular page or state - not just its start page - even though the
move is a full page load that keeps nothing in memory.

**The shape.** A plain anchor (never the router's `Link`, which knows only
its own application's routes) to an address that says what to open: a path
below the application's name for an application with a router, or a query
for one that reads its start state from the address. The target reads the
address once, when it starts. Every application also carries a plain link
back to the site's start.

**Code.**

The animation application's header: two links into its own pages by query,
and one back to the site's start - all plain anchors, all full page loads:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
            header { class: "flex flex-wrap items-baseline justify-between gap-3",
                h1 { id: "page-title", class: "text-2xl font-semibold text-white", "Animation" }
                nav { class: "flex gap-4 text-sm",
                    a { id: "nav-demo", href: "/animation/", class: "text-sky-300 hover:text-sky-200", "The demo scenes" }
                    a { id: "nav-on-the-page", href: "/animation/?scene=on-the-page", class: "text-sky-300 hover:text-sky-200", "On the page" }
                    a { href: "/", class: "text-sky-300 hover:text-sky-200", "All applications" }
                }
```

What the target does with the address when it starts:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
/// True for the address `?scene=on-the-page`: the page that shows drawing ON THE PAGE (a
/// frameless, transparent canvas over the page's own background) instead of the demo.
fn on_the_page() -> bool {
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    search.trim_start_matches('?').split('&').any(|pair| pair == "scene=on-the-page")
}
```

The graphics application picks its first scene the same way, so a link from
anywhere (`/graphics/?scene=text`) opens that scene:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
    // `?scene=on-the-page` opens the page scene directly.
    let mut scene = use_signal(|| {
        let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
        if search.trim_start_matches('?').split('&').any(|pair| pair == "scene=on-the-page") {
            SceneKind::OnThePage
        } else if search.trim_start_matches('?').split('&').any(|pair| pair == "scene=text") {
            SceneKind::Text
        } else if search.trim_start_matches('?').split('&').any(|pair| pair == "scene=letting-go") {
            SceneKind::LettingGo
        } else if let Some(kind) = DemoKind::from_query() {
            SceneKind::Demo(kind)
        } else {
            SceneKind::Viewer
        }
    });
```

**Watch for.**
- An address below a named application must carry the name
  (`/animation/?scene=...`); the base path the build gives dx applies to the
  router and the assets, not to addresses you write by hand.
- For an application with a router, a deep link is a path:
  `/sales/orders` opens that page directly (the backend answers every
  non-file address below `/sales` with sales' `index.html`, and the router
  takes it from there).
- Keep what you put in the address small and readable - a scene name, an id.
  Anything larger, or private, belongs on the backend (see "Decide where state
  that several applications need lives").
- The address is a public interface between two separately built crates:
  nothing checks at build time that the target still understands it.

**See also.** AGENT-README.txt, SEVERAL FRONTEND APPLICATIONS (EVERYTHING IS
SHARED); in the CodeBrix.WebPlatform blueprints, "Link between frontend
applications with a plain anchor" and "Carry a search in the address and
follow it from the page".

### Keep one look across applications without a shared stylesheet

**Also seen in.** CodeBrix.WebPlatform/samples/ApplicationSplitter/frontends/*/index.html (three DIFFERENT looks on purpose)

**When you want this.** Several applications of one site should look like one
site, but each builds its own stylesheet.

**The shape.** Each application's stylesheet is generated from its own
`tailwind.css` and its own sources, so it carries only the classes that
application uses. A common look comes from using the same utility classes:
GraphicsDemo's two applications have the same `index.html` but for the
favicon's address, the same dark base classes on `<html>` and `<body>`, and
the same text colours in their headers. The site's own page at `/` is not a
frontend application and carries a small stylesheet of its own in
`wwwroot/` with the same palette.

**Code.**

```html
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/index.html -->
<!DOCTYPE html>
<html lang="en" class="scheme-dark bg-slate-950">
    <head>
        <title>{app_title}</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
        <!-- The address starts with this application's name, as the build program gives it to dx. -->
        <link rel="icon" type="image/x-icon" href="/graphics/assets/favicon.ico">
    </head>
    <body class="min-h-dvh bg-slate-950 font-sans text-slate-100 antialiased">
        <div id="main"></div>
    </body>
</html>
```

The animation application's `index.html` is the same file with
`/animation/assets/favicon.ico` as the icon's address.

**Watch for.**
- Repetition of classes between applications is the price of separate
  stylesheets. For more than a base look, the documented route is a shared
  path crate of components with an `@source` line in each `tailwind.css`
  (see "Share components of your own between applications through a path
  crate").
- Write every class name as a complete literal so Tailwind finds it ("Make
  every class name visible to the scanner" in the CodeBrix.WebPlatform
  blueprints, BLUEPRINTS-StylingAndTheming.md).
- The root page's `site.css` uses `prefers-color-scheme` and no Tailwind; it
  is served `no-cache` like every `wwwroot/` file ("Put a page of your own at
  the site root when every application has a name").
- Different looks are as easy: ApplicationSplitter gives each application its
  own fixed theme ("Give each application its own fixed theme, light or
  always dark" in the CodeBrix.WebPlatform blueprints).

**See also.** AGENT-README.txt, THE PACKAGED TAILWIND and CODE SPLITTING
(THE STYLESHEET'S NAME).

### Cache each application on its own

**When you want this.** A returning visitor should download nothing of an
application that did not change - even when another application of the site
did.

**The shape.** Every application's files live in its own folder of
`frontend-built/` and are addressed below its own name. A Release build names
each `.wasm`, `.js` and `.css` after its content (`name-dxh<hash>.ext`); by
default the backend sends those with `public, max-age=31536000, immutable`, and every
other file - each application's `index.html`, its fallback answers, every
`wwwroot/` file, an asset declared without a hash - with `no-cache`, so the
browser revalidates it. An unchanged application built again in the same
folder gets the same names and bytes, and a build of one application
replaces only its own folder.

**Code.**

One application's two kinds of asset: the stylesheet gets a hashed name
(cached for a year), the favicon a fixed one (revalidated on each load):

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/main.rs
/// The Tailwind stylesheet the platform's frontend build generates from tailwind.css (build output,
/// at the platform's fixed path assets/generated/tailwind.css).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed
/// path `index.html` also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));
```

**Watch for.**
- A visitor moving from one application to another downloads the second
  application's files once; after that, both are cached independently.
  Changing one application renames only its files.
- In a SPLIT application, a change that makes a source file longer or shorter
  can rename every piece and the main `.wasm`: that one application is
  downloaded again. Separate applications contain that cost to the one that
  changed.
- Build a deployed site in one fixed folder: the compiled code carries
  absolute paths, so another folder gives other names.
- `wasm-bindgen`'s snippets carry their hash in the folder name, not the file
  name, so they are revalidated on each page load.
- A Release build gives every compressible file `.br` and `.gz` copies,
  served in its place with the same Cache-Control.

**See also.** AGENT-README.txt, THE BUILT FRONTEND FOLDER AND wwwroot/
(CACHE-CONTROL), CODE SPLITTING (FILE NAMES AND THE BROWSER'S CACHE),
COMPRESSION; "Keep a split application's file names stable between builds"
in the CodeBrix.WebPlatform blueprints.

## Testing

### Decide which projects get tests, and keep the fast ones apart from the container ones

**Also seen in.** every sample's MAINTAINER-README.txt

**When you want this.** You are deciding what in a new application deserves a
.NET test project, and how a developer runs the quick ones without Docker.

**The shape.** The samples split tests by what they need, one project per
library under test:
- pure rules (WorkSite.Core.Tests, PlotterDemo.Station.Tests): no I/O, no
  host, milliseconds;
- asset libraries and file sources (every *.Assets.Tests): files beside the
  assembly, no host;
- the backend over HTTP (WorkSite.Api.Tests in memory, BrixInvaders.Api.Tests
  on a real port);
- the data layer and the API against a PostgreSQL container
  (WorkSite.DataAccess.Tests, WorkSite.Api.Tests) - the only ones that need
  Docker; they fail, not skip, when Docker cannot be reached;
- the build program (WorkSite.BuildFrontend.Tests), including the map of the
  real backend.
What the samples leave out of .NET tests is said in their MAINTAINER-READMEs:
what is checked by building and looking in a browser, what the libraries'
own tests already cover, and what in-page self-tests check.

**Code.**

```text
# From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/MAINTAINER-README.txt
  - ONE TEST PROJECT, for the backend's assets (tests/GraphicsDemo.Assets
    .Tests); everything else the sample proves is checked by building it and
    looking at it in a browser (CHECKING IN A BROWSER below). What the glTF
    loader makes of the model files is checked on the repository's test side
    (the reference converter tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests
    .GltfReference LINKS this sample's Models/ folder).
```

```text
# From CodeBrix.WebPlatform/samples/ApplicationSplitter/MAINTAINER-README.txt
  - NO TEST PROJECTS: what the sample proves is checked by building it and
    looking at it in a browser (CHECKING IN A BROWSER below). The platform's
    behaviour is tested in the libraries' own test projects.
```

**Watch for.**
- The samples do not test the platform itself (routing, the error body's
  writer, file-source serving rules in general); they test that THEIR
  declarations, files and rules meet it.
- No sample's test project uses traits or categories to separate slow
  tests; separation is by project. `dotnet test --solution` runs them all,
  and `dotnet test --project <one project>` runs one without the others. (The
  ControlGallery sample's MAINTAINER-README uses `--filter-class` only to run
  a single test class.)
- In these samples frontend behaviour is tested in Rust (`cargo test` in the
  crates) and in in-page self-tests. Driving the built page in a browser from
  .NET is the PlayTest library's job (the ControlGallery sample).

### Gather every problem into a list and assert the list is empty

**Also seen in.** GameEngineDemo `Every_file_name_the_frontend_asks_for_is_served`
(`missing.Should().BeEmpty()`); WorkSite `the_frontend_states_no_fact_about_the_backend_by_hand`

**When you want this.** One test walks many items (every model file, every
name the frontend asks for) and you want ONE run to report every bad item, not
stop at the first.

**The shape.** Build a `List<string>` of sentences while walking, then assert
`problems.Should().BeEmpty()`; the failure message prints the whole list.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    [Fact]
    public void Every_model_file_is_a_gltf_2_binary_whose_external_files_are_served_from_its_pack()
    {
        //Arrange
        List<string> problems = new List<string>();

        //Act
        foreach (string name in Library.ModelNames.Where(name => !ModelLibrary.IsBuilt(name)))
        {
            string pack = Library.PackOf(name);
            using JsonDocument json = GlbJson(Library.GetFile(Library.FileOf(name)).Bytes);
            JsonElement root = json.RootElement;
            if (root.GetProperty("asset").GetProperty("version").GetString() != "2.0") problems.Add(name + ": not glTF 2.0");
            foreach (string array in new[] { "images", "buffers" })
            {
                if (!root.TryGetProperty(array, out JsonElement items)) continue;
                foreach (JsonElement item in items.EnumerateArray())
                {
                    if (!item.TryGetProperty("uri", out JsonElement uri)) continue;
                    string path = pack + "/" + Uri.UnescapeDataString(uri.GetString());
                    if (Library.GetFile(path) == null) problems.Add(name + ": " + array + " names '" + uri.GetString() + "', which is not served as " + path);
                }
            }
        }

        //Assert
        problems.Should().BeEmpty();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/tests/GameEngineDemo.Assets.Tests/GameEngineDemoFileSourceTests.cs
    [Fact]
    public void Every_file_name_the_frontend_asks_for_is_served()
    {
        //Arrange: every "Kenney/...", "Fonts/...", "Music/..." and "Maps/..." string in the frontend's Rust.
        var src = Path.Combine(SampleFolder.Path, "frontend", "src");
        var asked = Directory.GetFiles(src, "*.rs", SearchOption.AllDirectories)
            .SelectMany(f => Regex.Matches(File.ReadAllText(f), "\"((?:Kenney|Fonts|Music|Maps)/[^\"]+)\"").Select(m => m.Groups[1].Value))
            .Distinct()
            .ToList();

        //Act
        var missing = asked.Where(n => Source.FindFile(n) == null).ToList();

        //Assert
        asked.Should().HaveCountGreaterThan(8);
        missing.Should().BeEmpty();
    }
```

**Watch for.** Assert the walk found something (`asked.Should().HaveCountGreaterThan(8)`):
an empty problem list from an empty walk proves nothing - the same trap as
`OnlyContain` on an empty collection.

**See also.** "Prove a model file's external files and clips exist by reading
its JSON chunk", which explains the glTF test shown here.

### Test an asset library: what it serves, what it refuses, and that it reads once

**Also seen in.** `tests/GraphicsDemo.Assets.Tests/EnvironmentLibraryTests.cs`, `CaptionLibraryTests.cs`, `SvgDocumentLibraryTests.cs`, `LottieLibraryTests.cs` (a `[Theory]` with `[InlineData]` per file) - each checks the content, "read once" and the ETag shape.

**When you want this.** The backend's asset library decides which bytes reach the
browser. Its rules - the content types, the names it refuses, the caching tag -
are worth pinning without starting a web host or a browser.

**The shape.** A test project references only the assets library (not the
backend) and uses xUnit v3 with SilverAssertions. Each test class keeps one
library instance in a static field, as the backend keeps one singleton. Tests
check that a known file comes back with its content type and its bytes
unchanged, that a list of hostile or wrong paths all come back null, that two
calls return the same object (`ReferenceEquals`), and that the ETag is a quoted
64-digit lower-case hex string.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/GraphicsDemo.Assets.Tests.csproj -->
  <ItemGroup>
    <ProjectReference Include="..\..\backend\GraphicsDemo.Assets\GraphicsDemo.Assets.csproj" />
  </ItemGroup>
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    [Fact]
    public void GetFile_refuses_licence_files_unknown_paths_and_paths_not_written_as_embedded()
    {
        //Arrange
        string[] paths =
        {
            "survival-kit/LICENSE-Kenney-survival-kit.txt",
            "survival-kit/no-such.glb",
            "Survival-Kit/tree.glb",
            "survival-kit/../survival-kit/tree.glb",
            "survival-kit\\tree.glb",
            "/survival-kit/tree.glb",
            "tree.glb",
            "",
            null,
        };

        //Act
        List<string> served = paths.Where(path => Library.GetFile(path) != null).ToList();

        //Assert
        served.Should().BeEmpty();
    }

    [Fact]
    public void A_model_file_is_read_once_and_carries_a_strong_etag_of_its_bytes()
    {
        //Arrange
        ModelFile first = Library.GetFile("cube-pets/animal-cat.glb");

        //Act
        ModelFile again = Library.GetFile("cube-pets/animal-cat.glb");

        //Assert
        ReferenceEquals(first, again).Should().BeTrue();
        first.ETag.Should().MatchRegex("^\"[0-9a-f]{64}\"$");
        first.ETag.Should().NotBe(Library.GetFile("cube-pets/animal-dog.glb").ETag);
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/FontLibraryTests.cs
    [Fact]
    public void GetFont_answers_null_for_a_name_that_is_not_an_embedded_font()
    {
        //Arrange
        string[] names = { "no-such-font.ttf", "OFL.txt", "roboto-regular", "../roboto/Roboto-Regular.ttf", null };

        //Act
        bool any = false;
        foreach (string name in names) any |= Library.GetFont(name) != null;

        //Assert
        any.Should().BeFalse();
    }
```

A decoded picture checked through its header:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/PictureLibraryTests.cs
    [Fact]
    public void CubePetsColormap_is_decoded_into_the_pixel_form()
    {
        //Arrange
        PicturePixels picture = Library.CubePetsColormap;

        //Act
        uint width = BinaryPrimitives.ReadUInt32LittleEndian(picture.Bytes.AsSpan(8, 4));
        uint height = BinaryPrimitives.ReadUInt32LittleEndian(picture.Bytes.AsSpan(12, 4));

        //Assert
        picture.Bytes.AsSpan(0, 4).ToArray().Should().Equal(new byte[] { (byte)'C', (byte)'B', (byte)'P', (byte)'X' });
        picture.Name.Should().Be(PictureLibrary.CubePetsColormapName);
        width.Should().Be(512u);
        height.Should().Be(512u);
        picture.Bytes.Length.Should().Be(PicturePixels.HeaderLength + (512 * 512 * 4));
        ReferenceEquals(picture, Library.CubePetsColormap).Should().BeTrue();
        picture.ETag.Length.Should().Be(66);
    }
```

**Watch for.**
- The refused-paths list is the security test of the file actions: a licence
  file, a wrong case, `..`, a backslash, a leading slash, a bare file name, an
  empty string and null.
- The test project takes the same test packages as the repository's own test
  projects; its project file is the source of truth for them.
- The tests read the real embedded files: they also prove the
  `EmbeddedResource` items and logical names are right.

**See also.** "Read each asset once, on first use, safely from several
requests" and "Serve model files unchanged from [WireFile] actions without
forming a file path" in BLUEPRINTS-ModelAndAssetDelivery.md.

### Prove a model file's external files and clips exist by reading its JSON chunk

**When you want this.** The backend serves `.glb` files it never parses, but the
frontend will ask for every file they name and play the clips your scene names.
You want a missing texture or a misspelt clip caught in a .NET test, not in a
browser.

**The shape.** A small helper reads the glTF 2.0 binary container's header and
parses its first chunk (JSON) with `System.Text.Json`. One test walks every model
file, resolves each `images[].uri` and `buffers[].uri` against the model's pack
and asks the library for it; another collects the `animations[].name` values of
each actor's model and checks every clip the scene layout names.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    /// <summary>The JSON chunk of a .glb file (glTF 2.0 binary container: a 12-byte header, then the JSON chunk).</summary>
    private static JsonDocument GlbJson(byte[] glb)
    {
        BinaryPrimitives.ReadUInt32LittleEndian(glb).Should().Be(0x46546C67u, "a .glb file starts with 'glTF'");
        BinaryPrimitives.ReadUInt32LittleEndian(glb.AsSpan(4)).Should().Be(2u, "the container is glTF 2.0");
        int length = (int)BinaryPrimitives.ReadUInt32LittleEndian(glb.AsSpan(12));
        BinaryPrimitives.ReadUInt32LittleEndian(glb.AsSpan(16)).Should().Be(0x4E4F534Au, "the first chunk is JSON");
        return JsonDocument.Parse(glb.AsMemory(20, length));
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    [Fact]
    public void Every_model_file_is_a_gltf_2_binary_whose_external_files_are_served_from_its_pack()
    {
        //Arrange
        List<string> problems = new List<string>();

        //Act
        foreach (string name in Library.ModelNames.Where(name => !ModelLibrary.IsBuilt(name)))
        {
            string pack = Library.PackOf(name);
            using JsonDocument json = GlbJson(Library.GetFile(Library.FileOf(name)).Bytes);
            JsonElement root = json.RootElement;
            if (root.GetProperty("asset").GetProperty("version").GetString() != "2.0") problems.Add(name + ": not glTF 2.0");
            foreach (string array in new[] { "images", "buffers" })
            {
                if (!root.TryGetProperty(array, out JsonElement items)) continue;
                foreach (JsonElement item in items.EnumerateArray())
                {
                    if (!item.TryGetProperty("uri", out JsonElement uri)) continue;
                    string path = pack + "/" + Uri.UnescapeDataString(uri.GetString());
                    if (Library.GetFile(path) == null) problems.Add(name + ": " + array + " names '" + uri.GetString() + "', which is not served as " + path);
                }
            }
        }

        //Assert
        problems.Should().BeEmpty();
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    [Fact]
    public void Every_actor_names_a_clip_its_model_file_has()
    {
        //Arrange
        List<string> missing = new List<string>();

        //Act
        foreach (ViewerActor actor in ViewerSceneLayout.Actors)
        {
            using JsonDocument json = GlbJson(Library.GetFile(Library.FileOf(actor.Model)).Bytes);
            HashSet<string> clips = Names(json.RootElement, "animations").ToHashSet(StringComparer.Ordinal);
            foreach (string clip in actor.Routine.Append(actor.Clip).Where(clip => clip != null))
            {
                if (!clips.Contains(clip)) missing.Add(actor.Model + ": " + clip);
            }
        }

        //Assert
        missing.Should().BeEmpty();
    }
```

**Watch for.**
- The URI is unescaped (`Uri.UnescapeDataString`) before it is joined to the
  pack, as the loader resolves it.
- Collecting every problem into a list and asserting it is empty reports all of
  them in one run.
- What the graphics crate's loader makes of the files is tested elsewhere (on
  the repository's own test side, which links this sample's Models folder); these
  tests stay with what the backend owns.

**See also.** "Gather every problem into a list and assert the list is empty";
"Serve model files unchanged from [WireFile] actions without forming a file
path" in BLUEPRINTS-ModelAndAssetDelivery.md.

### Test a model built in code and that its blob is the same every time

**Also seen in.** `ModelLibraryTests.cs` (`Ground_is_a_grass_plane_facing_up`, and the blob header test below); `MorphShapeModelTests.cs` (the sphere, the targets and the clip).

**When you want this.** A model built in code is served as a blob with an ETag
made from its bytes. If the build were not deterministic, every backend start
would change the ETag and defeat the browser's cache; and a wrong header would
make the crate's reader refuse it.

**The shape.** Build the model through the library and again through
`ModelDataWriter.Write(ModelLibrary.BuildModelSet(name))` and compare the bytes.
Check the blob's header against `ModelDataFormat` (magic, major and minor
version, the length field) and its 16-byte alignment, that only the models built
in code have blobs, and that the blob is built once.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/MorphShapeModelTests.cs
    [Fact]
    public void The_library_writes_it_as_a_blob_of_its_own()
    {
        //Arrange
        ModelLibrary library = new ModelLibrary();

        //Act
        ModelBlob blob = library.GetModelBlob(MorphShapeModel.Name);
        byte[] again = ModelDataWriter.Write(ModelLibrary.BuildModelSet(MorphShapeModel.Name));

        //Assert
        blob.Should().NotBeNull();
        blob.Models.Single().Name.Should().Be("morph-shape");
        blob.TextureCount.Should().Be(0);
        blob.Bytes.Should().Equal(again, "the shape is built the same way every time");
        (blob.Length % 16).Should().Be(0);
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    [Fact]
    public void Blobs_are_written_only_for_the_models_built_in_code_carry_the_format_header_and_are_built_once()
    {
        //Arrange
        ModelBlob ground = Library.GetModelBlob("ground");

        //Act
        ReadOnlySpan<byte> bytes = ground.Bytes;

        //Assert
        bytes.Slice(0, 4).ToArray().Should().Equal(ModelDataFormat.Magic.ToArray());
        BinaryPrimitives.ReadUInt16LittleEndian(bytes.Slice(4)).Should().Be((ushort)ModelDataFormat.MajorVersion);
        BinaryPrimitives.ReadUInt16LittleEndian(bytes.Slice(6)).Should().Be((ushort)ModelDataFormat.MinorVersion);
        BinaryPrimitives.ReadUInt32LittleEndian(bytes.Slice(16)).Should().Be((uint)ground.Length);
        (ground.Length % 16).Should().Be(0);
        Library.GetModelBlob("ground").Should().BeSameAs(ground);
        ground.ETag.Should().MatchRegex("^\"[0-9a-f]{64}\"$");
        ground.TextureCount.Should().Be(0);
        ground.Models.Single().Name.Should().Be("ground");
        ground.Models.Single().VertexCount.Should().Be(4);
        ground.Models.Single().TriangleCount.Should().Be(2);
        Library.GetModelBlob("tree").Should().BeNull();
        Library.GetModelBlob("no-such-model").Should().BeNull();
    }
```

**Watch for.**
- `BuildModelSet` is public and static precisely so a test can build a fresh set
  without going through the library's cache.
- The header offsets in the test (magic at 0, versions at 4 and 6, length at 16)
  are what the test asserts; the format's constants come from `ModelDataFormat`,
  not from numbers in the test.

**See also.** "Build a model in code on the backend and serve it as a model
data blob" and "Build a morph-target model with a weights clip in code" in
BLUEPRINTS-ModelAndAssetDelivery.md.

### Pin the backend's scene layout to its placement formulas

**When you want this.** The backend sends a scene layout whose numbers the
frontend turns into world matrices with the same formulas. A test on the
backend's side keeps the data and its formulas from drifting.

**The shape.** Compute the expected `Matrix4x4` from the documented formula
(scale, then rotation about Y, then translation) with literal numbers, and
compare with the layout's `World` / `WorldAt(t)`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    [Fact]
    public void Props_are_placed_by_the_scene_layout()
    {
        //Arrange
        ViewerProp patch = ViewerSceneLayout.Props.First(prop => prop.Model == "patch-grass-large");
        ViewerProp tree = ViewerSceneLayout.Props[0];

        //Act
        Matrix4x4 expected = Matrix4x4.CreateScale(2.6f) * Matrix4x4.CreateRotationY(0.3f + MathF.PI) * Matrix4x4.CreateTranslation(MathF.Sin(0.3f) * 10.5f, 0f, MathF.Cos(0.3f) * 10.5f);

        //Assert
        ViewerSceneLayout.Props.Count.Should().Be(21);
        tree.Model.Should().Be("tree");
        tree.World.Should().Be(expected);
        tree.Lift.Should().Be(0f);
        patch.Lift.Should().Be(0.03f);
        patch.Translation.Y.Should().Be(0.03f);
        ViewerSceneLayout.PropModels().Should().Equal("tree", "tree-tall", "tree-autumn", "rock-a", "rock-b", "rock-c", "barrel", "campfire-pit", "patch-grass-large", "fence");
    }
```

**Watch for.**
- Exact equality of matrices works here because both sides do the same float
  operations in the same order; a position computed another way is compared
  with a tolerance (`Length() < 1e-5f` in the actors test).

**See also.** "Let the backend describe a scene and say where each model comes
from" in BLUEPRINTS-ModelAndAssetDelivery.md.

### Check the graphics crate's async texture and buffer paths

**When you want this.** An in-page self-test of what only a real browser GPU
can answer: a render target read back (colour and depth), a texture region
written, copied on the GPU and read back, a buffer filled through its mapping
at creation, and pipelines and bundles built with WebGPU's verdict awaited.

**The shape.** Small async functions each return `"ok (...)"` or
`"FAILED: ..."`, spawned once from `use_hook`, their results shown in spans
with stable ids that a browser test can read.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_scene.rs
/// Clears a headless target (colour and Depth32Float) and reads both back.
async fn check_headless_readback(graphics: &GraphicsContext) -> String {
    let target = match graphics.create_headless_target(64, 48, HeadlessTargetOptions::default()) {
        Ok(target) => target,
        Err(error) => return format!("FAILED: {error}"),
    };
    let mut frame = graphics.begin_frame();
    if let Err(error) = frame.begin_render_pass_to(&target.view(), Some(Color4::new(0.2, 0.4, 0.6, 1.0)), Some(0.25)).map(drop) {
        return format!("FAILED: {error}");
    }
    if let Err(error) = frame.submit() {
        return format!("FAILED: {error}");
    }
    let rgba = match target.read_rgba().await {
        Ok(rgba) => rgba,
        Err(error) => return format!("FAILED: {error}"),
    };
    let depth = match target.read_depth().await {
        Ok(depth) => depth,
        Err(error) => return format!("FAILED: {error}"),
    };
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_scene.rs
    let region = TextureRegion::new(2, 3, 4, 2);
    let pixels: Vec<u8> = (0..4 * 2 * 4).map(|i| (i * 7 + 1) as u8).collect();
    if let Err(error) = first.write_region(&region, &pixels).and_then(|_| first.copy_to(&second).map(drop)) {
        return format!("FAILED: {error}");
    }
    match second.read_region(&region).await {
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_scene.rs
    let values = [5u32, 6, 7, 0xC0DE];
    let buffer = match graphics.create_mapped_buffer(16, wgpu::BufferUsages::STORAGE, Some("mapped check")) {
        Ok(buffer) => buffer,
        Err(error) => return format!("FAILED: {error}"),
    };
    if let Err(error) = buffer.write_mapped(&values, 0) {
        return format!("FAILED: {error}");
    }
    buffer.unmap();
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/more_scene.rs
/// Builds the compute pipeline and an (empty) render bundle with WebGPU's verdict awaited.
async fn check_awaited_builds(graphics: &GraphicsContext) -> String {
    let shader = graphics.create_shader(include_str!("more_compute.wgsl"), Some("more compute (checked)"));
    if let Err(error) = graphics.create_compute_pipeline(&shader).build_checked().await {
        return format!("FAILED: {error}");
    }
    let recorder = graphics.create_render_bundle_with_formats(&[wgpu::TextureFormat::Rgba8Unorm], &RenderBundleOptions { label: Some("empty (checked)".to_string()), ..RenderBundleOptions::default() });
    match recorder.finish_checked(None).await {
        Ok(bundle) if bundle.command_count() == 0 => "ok".to_string(),
        Ok(bundle) => format!("FAILED: {} commands", bundle.command_count()),
        Err(error) => format!("FAILED: {error}"),
    }
}
```

**Watch for.** `graphics.begin_frame()` (not a canvas frame) records work of
its own that `submit()` sends - the way to render off-screen outside the
canvas host's frame.

### Check the GPU wave field against its CPU twin in the page

**When you want this.** Prove in a real browser that the GPU simulation
matches the reference: same calls, same steps, compare.

**The shape.** A button spawns an async probe: a small `WaveField` and a
`CpuWaveField` with the same options get the same rain and drop; a loop steps
both with the same delta (`graphics.begin_frame()`, `update`, `submit()` for
the GPU side); then the GPU picture is read back (`surface().read_pixels(0)`)
and `height_difference` reports the largest difference.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
async fn probe(graphics: &GraphicsContext) -> Result<String, String> {
    let e = |e: GraphicsException| e.to_string();
    let options = WaveFieldOptions { columns: 64, rows: 64, size: Vec2::new(4.0, 4.0), label: Some("probe".to_string()), ..WaveFieldOptions::default() };
    let mut gpu = graphics.create_wave_field(&options).map_err(e)?;
    let mut cpu = CpuWaveField::new(&options).map_err(e)?;
    let rain = WaveRain { rate: 6.0, ..WaveRain::default() };
    gpu.set_rain(Some(rain));
    cpu.set_rain(Some(rain));
    let drop = WaveDrop::at(Vec2::new(1.3, 2.1));
    gpu.drop(drop);
    cpu.drop(drop);
    for _ in 0..100 {
        let mut frame = graphics.begin_frame();
        gpu.update(&mut frame, 1.0 / 60.0).map_err(e)?;
        frame.submit().map_err(e)?;
        cpu.update(1.0 / 60.0);
    }
    let picture = gpu.surface().read_pixels(0).await.map_err(e)?;
    let difference = cpu.height_difference(&picture).map_err(e)?;
    Ok(format!("{} GPU steps, {} CPU steps, largest height difference {:.2e}", gpu.steps_taken(), cpu.steps_taken(), difference))
}
```

### Work out the colour a pixel should show after tone mapping, on the CPU

**When you want this.** A browser test reads pixels from the canvas and needs
the expected colour of a known surface: decode the authored sRGB colour to
linear, run the same tone curve on the CPU, encode back.

**The shape.** `ToneMapper::map(linear, operator, exposure)` is the GPU curve
on the CPU; `camera.world_to_canvas` gives where to read. The demo publishes
"canvas x,y; authored colour; expected colour" read-outs for a test to use.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
        for (key, q) in PROBES {
            let p = q + Vec2::new(POOL_SIZE.x / POOL_SIZE.y * 0.5, 0.5);
            let world = floor_point(self.floor_choice, p);
            let at = frame.camera.world_to_canvas(world, frame.css.0, frame.css.1);
            let mosaic = rosette_cpu(q);
            let linear = Vec3::new(decode(mosaic.x), decode(mosaic.y), decode(mosaic.z));
            let shown = ToneMapper::map(linear, ToneMapOperator::KhronosPbrNeutral, 1.0);
            let shown = Vec3::new(encode(shown.x), encode(shown.y), encode(shown.z));
            self.probes.push(Readout::new(key, "Mosaic probe: canvas x,y (CSS px); mosaic colour; expected on screen with the effects off", format!("{:.1},{:.1};{};{}", at.x, at.y, bytes(mosaic), bytes(shown))));
        }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/demos/water_pond.rs
fn decode(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn encode(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
```

**Watch for.** The floor pattern's WGSL functions (`pool_mosaic.wgsl`) are
mirrored line for line on the CPU by the function the probe loop calls, in
`water_pond.rs`; keep the two in step when either changes.

### Check a scene's pixels at sample points from the page

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs, missing.rs (the sample points), coverage_text.rs (a scene's own pixel check)

**When you want this.** A browser test (or a person) must confirm that a scene
really drew what it should - something drawn here, nothing there, half
coverage, two places differing - without comparing against a stored image.

**The shape.** A scene lists sample points: a name, a place in frame units and
an expectation (`Expect`). A page button asks the layer's control for its own
pixels with `read_pixels_for_testing` - only what this layer drew, without the
layers below, as straight-alpha RGBA rows, handed back a frame or two later.
The callback maps each frame point to a pixel through the calibration's drawing
rectangle, tests each expectation, and writes one PASS/FAIL line per point and
a summary line ("points=.. passed=.. failed=..") into a signal shown in a
`pre`. A scene with no points may supply a check of its own instead.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/mod.rs
/// What a sample point of the "shapes" scene should show in the layer's own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Expect {
    /// Drawn (alpha above 200 of 255).
    Drawn,
    /// Not drawn (alpha below 30; the scene's backdrop is left out under these points).
    Empty,
    /// Half covered (alpha between 100 and 160 of 255).
    Translucent,
    /// A colour different from the sample point `index` of the same list (some channel by more
    /// than 12 of 255).
    Differs(usize),
    /// Some pixel of the box (width, height in frame units, from the point) drawn (alpha above
    /// 200 of 255).
    InkInBox(f32, f32),
    /// No pixel of the box drawn (every alpha below 30 of 255).
    NoInkInBox(f32, f32),
}

/// A sample point: what, where (frame units), and what it should show.
#[derive(Clone, Debug, PartialEq)]
pub struct SamplePoint {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub expect: Expect,
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/page.rs
/// Reads the layer's own pixels and checks the scene's sample points (a run-check, not an image
/// comparison): one line per point, and a summary.
fn check_points(control: &AnimationLayerControl, state: &Rc<RefCell<DemoState>>, mut out: Signal<String>) {
    let points = {
        let s = state.borrow();
        s.catalog.scenes[s.index].checks()
    };
    if points.is_empty() {
        // A scene's own pixel check (the "coverage-text" scene), else nothing to check.
        let own = {
            let s = state.borrow();
            s.catalog.scenes[s.index].pixel_check()
        };
        match own {
            Some(check) => control.read_pixels_for_testing(move |pixels, w, h| out.set(if pixels.is_empty() { "no pixels were read".to_string() } else { check(&pixels, w, h) })),
            None => out.set("this scene has no sample points".to_string()),
        }
        return;
    }
    control.read_pixels_for_testing(move |pixels, w, h| {
        if pixels.is_empty() {
            out.set("no pixels were read".to_string());
            return;
        }
        let rect = CanvasCalibration::get_drawing_rect(w as f32, h as f32, (FRAME_WIDTH, FRAME_HEIGHT));
        let scale = rect.width / FRAME_WIDTH as f32;
        let read = |x: f32, y: f32| {
            let px = ((rect.x + x * scale) as u32).min(w - 1);
            let py = ((rect.y + y * scale) as u32).min(h - 1);
            let k = ((py * w + px) * 4) as usize;
            [pixels[k], pixels[k + 1], pixels[k + 2], pixels[k + 3]]
        };
        let values: Vec<[u8; 4]> = points.iter().map(|p| read(p.x, p.y)).collect();
        // The largest alpha inside a box of frame units (every pixel of it).
        let max_alpha = |x: f32, y: f32, bw: f32, bh: f32| {
            let (x0, y0) = (((rect.x + x * scale) as u32).min(w - 1), ((rect.y + y * scale) as u32).min(h - 1));
            let (x1, y1) = (((rect.x + (x + bw) * scale) as u32).min(w - 1), ((rect.y + (y + bh) * scale) as u32).min(h - 1));
            let mut most = 0u8;
            for py in y0..=y1 {
                for px in x0..=x1 {
                    most = most.max(pixels[((py * w + px) * 4 + 3) as usize]);
                }
            }
            most
        };
        let mut failed = Vec::new();
        let mut lines = Vec::new();
        for (i, p) in points.iter().enumerate() {
            let v = values[i];
            let ok = match p.expect {
                Expect::Drawn => v[3] > 200,
                Expect::Empty => v[3] < 30,
                Expect::Translucent => v[3] > 100 && v[3] < 160,
                Expect::Differs(j) => (0..4).any(|c| (v[c] as i32 - values[j][c] as i32).abs() > 12),
                Expect::InkInBox(bw, bh) => max_alpha(p.x, p.y, bw, bh) > 200,
                Expect::NoInkInBox(bw, bh) => max_alpha(p.x, p.y, bw, bh) < 30,
            };
            if !ok {
                failed.push(p.name);
            }
            lines.push(format!("{} {:?} {} rgba={},{},{},{}", if ok { "PASS" } else { "FAIL" }, p.expect, p.name, v[0], v[1], v[2], v[3]));
        }
        out.set(format!("points={} passed={} failed={} size={}x{}\n{}", points.len(), points.len() - failed.len(), failed.len(), w, h, lines.join("\n")));
    });
}
```

**Watch for.**
- `read_pixels_for_testing` is for tests only, not an application feature. It
  is asynchronous (a browser cannot wait for the GPU) and a second request
  made while one is pending replaces it.
- An empty pixel buffer means nothing was read; report it rather than failing
  every point.
- Expectations are tolerant ranges (alpha above 200, below 30, between 100 and
  160; a difference above 12 in some channel), so the check holds at any device
  pixel ratio.

**See also.** "Declare sample points that a pixel run-check reads for a
scene"; "Give a scene a pixel check of its own".

### Declare sample points that a pixel run-check reads for a scene

**Also seen in.** page.rs `check_points` (the page side that reads the layer's pixels and judges them)

**When you want this.** A scene that shows many renderer features should be
checkable without a reference image: a browser test presses one button and gets
"points=.. passed=.. failed=.." for named points the scene itself declares, each
with what it should show (drawn, empty, half covered, different from another
point, ink somewhere in a box).

**The shape.** The scene implements `DemoScene::checks` and returns a list of
`SamplePoint { name, x, y, expect }` in frame units. Points that must differ
from another point refer to it by its index, so the helper that adds a point
returns that index. The page reads the layer's own pixels and evaluates every
point; nothing in the scene draws differently for the check.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
    fn checks(&self) -> Vec<SamplePoint> {
        let mut p = Vec::new();
        let mut add = |name: &'static str, row: usize, col: usize, dx: f32, dy: f32, expect: Expect| {
            let (x, y) = cell(row, col);
            p.push(SamplePoint { name, x: x + dx, y: y + dy, expect });
            p.len() - 1
        };
        add("star non-zero: centre filled", 0, 0, 75.0, 44.0, Expect::Drawn);
        add("star even-odd: centre empty", 0, 1, 75.0, 44.0, Expect::Empty);
        add("circles even-odd: hole empty", 0, 2, 75.0, 42.0, Expect::Empty);
        add("circles even-odd: ring filled", 0, 2, 75.0 + 27.0, 42.0, Expect::Drawn);
        add("circles non-zero: centre filled", 0, 3, 75.0, 42.0, Expect::Drawn);
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/shapes.rs
        let pad = add("linear pad: past the end", 2, 0, 130.0, 42.0, Expect::Drawn);
        let repeat = add("linear repeat: past the end differs from pad", 2, 1, 130.0, 42.0, Expect::Differs(pad));
        add("linear reflect: past the end differs from repeat", 2, 2, 130.0, 42.0, Expect::Differs(repeat));
```

**Watch for.**
- The scene deliberately draws no backdrop of its own - its session keeps the
  default transparent `background_fill_color` - so "empty" can be told from
  "drawn" by the layer's alpha alone. A scene that paints a full-frame
  background cannot use `Expect::Empty`.
- The session is made with `layer_opacity: 255`: the options' default layer
  opacity is not fully opaque, and layers would otherwise draw translucent.

**See also.** "Check a scene's pixels at sample points from the page";
"Give a scene a pixel check of its own".

### Give a scene a pixel check of its own

**Also seen in.** shapes.rs and missing.rs (declared sample points instead)

**When you want this.** What a scene must prove cannot be said as a few
"drawn / empty" points - for example that every partly covered pixel of small
text lies on the browser's blend line between text and background. The scene
supplies its own check over the layer's pixels and the same page button runs
it.

**The shape.** `DemoScene::pixel_check` returns `Some(Box<dyn Fn(&[u8], u32,
u32) -> String>)`. The page reads the layer's own pixels (straight RGBA, rows
from the top) and calls the function, which returns a report whose first line
is "points=.. passed=.. failed=..". The function maps frame units to device
pixels with `CanvasCalibration::get_drawing_rect` so it works at any canvas
size and pixel ratio.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
    fn pixel_check(&self) -> Option<PixelCheck> {
        Some(Box::new(check))
    }
}

/// The browser's sRGB-value blend of a colour at coverage `a` over a background, 0..255.
fn browser(c: Color, b: Color, a: f32) -> [f32; 3] {
    [(c.r, b.r), (c.g, b.g), (c.b, b.b)].map(|(c, b)| c as f32 * a + b as f32 * (1.0 - a))
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
/// The scene's pixel check (see the module's text).
fn check(pixels: &[u8], w: u32, h: u32) -> String {
    let rect = CanvasCalibration::get_drawing_rect(w as f32, h as f32, (FRAME_WIDTH, FRAME_HEIGHT));
    let scale = rect.width / FRAME_WIDTH as f32;
    let dev = |x: f32, y: f32| (((rect.x + x * scale).round() as i64).clamp(0, w as i64 - 1), ((rect.y + y * scale).round() as i64).clamp(0, h as i64 - 1));
    let px = |x: i64, y: i64| -> [u8; 4] {
        let k = ((y as usize) * w as usize + x as usize) * 4;
        [pixels[k], pixels[k + 1], pixels[k + 2], pixels[k + 3]]
    };
    let dist = |p: [u8; 4], c: Color| (p[0] as i32 - c.r as i32).abs().max((p[1] as i32 - c.g as i32).abs()).max((p[2] as i32 - c.b as i32).abs());
    let mut lines: Vec<String> = Vec::new();
    let mut infos: Vec<String> = Vec::new();
    let mut failed = 0;
    let mut points = 0;
    let mut report = |ok: bool, line: String| {
        points += 1;
        if !ok {
            failed += 1;
        }
        lines.push(format!("{} {}", if ok { "PASS" } else { "FAIL" }, line));
    };
```

Each check is one `report(ok, line)`; for example, a box drawn after a label
must cover it exactly in its own colour:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/coverage_text.rs
    // Draw order: the box drawn after the label covers it, exactly its colour.
    let (bx0, by0, bx1, by1) = ORDER_BOX;
    let (ax, ay) = dev(bx0, by0);
    let (bx, by) = dev(bx1, by1);
    let green = Color::from_rgb(0, 160, 0);
    let off = (ay + 1..by - 1).flat_map(|y| (ax + 1..bx - 1).map(move |x| (x, y))).filter(|(x, y)| dist(px(*x, *y), green) > 1).count();
    report(off == 0, format!("order: the box drawn after the label is its own colour ({off} pixels differ)"));
```

**Watch for.** The pixel readback the page uses
(`AnimationLayerControl::read_pixels_for_testing`) is a test aid, not an
application feature; the crate offers no pixel export for applications.

**See also.** "Check a scene's pixels at sample points from the page";
"Declare sample points that a pixel run-check reads for a scene".

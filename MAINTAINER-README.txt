================================================================================
MAINTAINER-README: CodeBrix.WebPlatform.WebGpu
Notes for people and agents MAINTAINING this repository - not for package
consumers
================================================================================

If you are CONSUMING the NuGet packages, stop reading and open AGENT-README.txt
instead. Everything below is about the repository itself: how it is laid out,
how it builds, how it is tested, how it is packaged, how the third-party code
it carries is kept and checked, and the conventions the source follows.

This repository follows the model of CodeBrix.WebPlatform (its own
MAINTAINER-README.txt is the fuller account of crate bundles, vendoring and
the licence gate); what is particular to this repository is written here.


PURPOSE AND SCOPE
=================
This repository produces three NuGet packages, each a package that brings a
crate bundle to a CodeBrix.WebPlatform frontend:

    PackageId:  CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever
    Project:    src/CodeBrix.WebPlatform.WebGpu/
                CodeBrix.WebPlatform.WebGpu.csproj
    Carries:    the vendored crates (wgpu, glam, png, zune-jpeg, harfrust and
                ab_glyph_rasterizer and their resolution) and the
                first-party crate codebrix-webgpu, in
                one archive, and the generated notices of the vendored
                crates; WebGpuCrates.Register() registers them.

    PackageId:  CodeBrix.WebPlatform.WebGpu.Graphics.ApacheLicenseForever
    Project:    src/CodeBrix.WebPlatform.WebGpu.Graphics/
                CodeBrix.WebPlatform.WebGpu.Graphics.csproj
    Carries:    the first-party crate codebrix-webgpu-graphics and the
                third-party crates ONLY it needs (gltf, gltf-json,
                gltf-derive, lazy_static and inflections: what gltf brings
                beyond the platform's and the WebGpu package's crates) in
                its own archive, and their notices (a hand-written header
                and a generated part);
                GraphicsCrates.Register() registers the WebGpu package's
                bundle first, then its own.

    PackageId:  CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever
    Project:    src/CodeBrix.WebPlatform.WebGpu.Animation/
                CodeBrix.WebPlatform.WebGpu.Animation.csproj
    Carries:    the first-party crate codebrix-webgpu-animation and the
                third-party crates ONLY it needs (kurbo, peniko, i_overlay,
                usvg, velato and what they bring beyond the platform's and
                the WebGpu package's crates; harfrust, with read-fonts and
                font-types, is the WebGpu package's) in its own archive, and their notices (a
                hand-written header and a generated part);
                AnimationCrates.Register() registers the WebGpu package's
                bundle first, then its own.

Assembly names and root namespaces are the package ids without the
".ApacheLicenseForever" suffix. License: Apache-2.0 (LICENSE at the root) for
the code written here; everything third-party keeps its own licence (see
NOTICES). Consumer documentation: AGENT-README.txt, ONE file shared by the
three packages and packed into each.

THE DEPENDENCY RULE (the owner's): WebGpu -> Core (exact pin). Graphics ->
Core (exact pin) + WebGpu (exact pin). Animation -> Core (exact pin) + WebGpu
(exact pin). Never Graphics <-> Animation, in the projects or in the crates
(the gate's "dependency-rule" group checks both). They do NOT carry the wgpu
crates: Graphics' and Animation's Register() call WebGpuCrates.Register()
first and add only their own bundles (codebrix-webgpu-graphics and
codebrix-webgpu-animation, each with the third-party crates only it needs -
never a crate the WebGpu package or the platform carries). Everything both
of them need (the context, the canvas host, layers, the clock, the maths, PNG
and JPEG decoding, text: fonts, shaping, rasterising, the glyph atlas) is in
codebrix-webgpu; only the APPLICATION puts their
renderers together.

THE FAMILY RULE (the owner's): the three packages (WebGpu, Graphics,
Animation) are built and published together from ONE build of the root
solution, with one version, and each pins the packages it depends on
EXACTLY: all three pin Core as Version="[x]", and Graphics and Animation pin
the WebGpu package of the same build as "[x]". Graphics and Animation reach
WebGpu through a ProjectReference, which NuGet would normally pack as a
minimum (version="x", meaning ">= x"). The shared file
src/CodeBrix.WebPlatform.WebGpu/ExactProjectReferencePins.targets, imported
by both projects, runs right after NuGet's _GetProjectReferenceVersions
target and rewrites the ProjectVersion metadata of
_ProjectReferencesWithVersions as "[x]" before the nuspec is generated, so
the nuspec reads version="[1.0.y.z]". The gate's "platform" group checks that
the target is there and that both projects import it. The pinned version is
the WebGpu project's own, evaluated from the clock in the same build: build
EARLY IN A UTC MINUTE and check the Release nuspecs before publishing (a
build that crosses a minute could pin a WebGpu version one minute off).


THE RULES OF THE PACKAGES
=========================
  - CORE, EXACT PIN. Each library references
    CodeBrix.WebPlatform.Core.ApacheLicenseForever at an EXACT version
    (Version="[x.y.z.w]"): its crates are chosen against one platform
    release. Graphics and Animation also reference the WebGpu project,
    packed as an exact pin (THE DEPENDENCY RULE and THE FAMILY RULE above),
    and nothing else. Never a reference to
    FrontendBuilder from a library.
  - THE COUPLING. Family versions are date stamps, and the pin is exact:
    EVERY REPUBLISH OF CORE FORCES A REPUBLISH OF THESE PACKAGES, rebuilt
    against that exact Core (and the WebGpu crate set re-resolved against
    that release's crates), or an application that updates the platform
    gets a NuGet restore error until they are republished.
  - THE STRICT RULE is checked HERE, so that a consumer never meets it:
    every vendored crate the platform's archive also holds is at the
    platform's version with the same content; none is at a version the
    platform does not carry (LibraryChecker, group "platform").
  - WebGPU ONLY. The crate set turns on no WebGL and no native backend.
  - LICENCE RULE. Everything a developer clones from this repository is
    available under Apache-2.0 or a more permissive licence (MIT, BSD, CC0,
    ISC; Zlib is approved for this repository by the owner). The allowlist
    in tools/licensing/license-allowlist.json is the owner's file: only he
    edits it.
  - NOTHING IS DOWNLOADED at build or test time (nuget.org restore
    excepted). No Node.js, no JavaScript of ours, no shell
    scripts, no GitHub workflow files - in vendored trees either (report one
    found in a crate; never delete a file from a vendored crate).


REPOSITORY LAYOUT
=================
    CodeBrix.WebPlatform.WebGpu.slnx
        The solution: the three libraries, the maintainer tool and, in the
        Tests folder, every test project and the test-side libraries they
        use (the materialize tests' sample backend, the glTF reference
        converter). Its "Solution Items" are the
        canonical files: .gitignore, AGENT-README.txt, EXTRAS-README.txt,
        global.json, icon-codebrix-128.png, LICENSE, MAINTAINER-README.txt,
        README-INDEX.txt, README.md, THIRD-PARTY-NOTICES.txt.
    global.json
        Pins the SDK (the family's current standard, with latestFeature
        roll-forward and no prerelease SDKs) and selects the
        Microsoft.Testing.Platform test runner. Copied from
        CodeBrix.WebPlatform; keep the two the same.
    .gitattributes, .gitignore
        See GIT AND THE VENDORED FOLDER.
    icon-codebrix-128.png
        The package icon.
    AGENTS.md, CLAUDE.md, .clinerules, .cursorrules, .windsurfrules,
    .cursor/rules/agent-readme.mdc, .github/copilot-instructions.md,
    .junie/guidelines.md
        The family's AI-agent pointer files, byte for byte the family's
        canonical copies. They only point at README-INDEX.txt; never edit
        them per repository. (.github holds that one pointer file and no
        workflow.)
    README.md, AGENT-README.txt, MAINTAINER-README.txt, EXTRAS-README.txt,
    README-INDEX.txt, THIRD-PARTY-NOTICES.txt
        The document set (see CODING CONVENTIONS, Documentation).
    src/CodeBrix.WebPlatform.WebGpu/
        WebGpuCrates.cs           the registration call, the paths, the
                                  notices
        InternalsVisibleTo.cs     names the test project
        buildTransitive/CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever
        .targets                  copies webgpu-crates/ into a consuming
                                  project's output folder
        Rust/webgpu-crates/       THE CRATE SET: Cargo.toml (names wgpu,
                                  glam, png, zune-jpeg, harfrust and
                                  ab_glyph_rasterizer and their
                                  features; never built into anything) and
                                  Cargo.lock (the pins)
        Rust/vendor/              the vendored crates, one name-version
                                  folder per crate: the platform's crates
                                  byte for byte the platform's copies
                                  (their masters), the others exactly as
                                  crates.io published them
        Rust/codebrix-webgpu/     THE FIRST-PARTY CRATE (Cargo.toml, src/,
                                  the JPEG test files under fixtures/):
                                  ours, carried in the archive in vendored
                                  form (see THE FIRST-PARTY CRATE)
        WebGpuCratesArchive.targets
                                  the archive writer (an inline MSBuild task;
                                  never packed)
        Rust/vendoring/wgpu/, Rust/vendoring/glam/, Rust/vendoring/png/,
        Rust/vendoring/zune-jpeg/, Rust/vendoring/harfrust/,
        Rust/vendoring/ab_glyph_rasterizer/
                                  UPGRADE-README.txt: what is particular to
                                  upgrading each library chosen by name
        Rust/notices/             notices-header-WebGpuCrates.txt (hand-
                                  written) and THIRD-PARTY-NOTICES-
                                  WebGpuCrates.txt (generated by the gate)
    src/CodeBrix.WebPlatform.WebGpu/ExactProjectReferencePins.targets
                                  the exact WebGpu pin of Graphics and
                                  Animation (THE FAMILY RULE); never packed
    src/CodeBrix.WebPlatform.WebGpu.Graphics/
        GraphicsCrates.cs         the registration call (WebGpu's first),
                                  the paths, the notices
        GraphicsRustCrate.cs      the crate's names
        buildTransitive/...targets  copies webgpu-graphics-crates/ into a
                                  consuming project's output folder
        Rust/codebrix-webgpu-graphics/
                                  THE GRAPHICS CRATE (Cargo.toml, src/, the
                                  WGSL under src/shaders/wgsl/, the test
                                  fixtures under fixtures/); see THE
                                  GRAPHICS CRATE
        Rust/graphics-crates/     THE GRAPHICS CRATE SET: Cargo.toml (names
                                  gltf and its features; never built into
                                  anything) and Cargo.lock (resolved against
                                  the platform's and the WebGpu set's locks)
        Rust/vendor/              the third-party crates ONLY this package
                                  carries (the glTF crates), exactly as
                                  crates.io published them (see VENDORED
                                  SNAPSHOTS)
        Rust/vendoring/gltf/UPGRADE-README.txt
                                  what is particular to upgrading gltf and
                                  the set
        Rust/notices/             notices-header-WebGpuGraphicsCrates.txt
                                  (hand-written: the crate is ours; the
                                  three tone-mapping sources of its shaders
                                  and the .hdr decoder's; the glTF crates'
                                  part) and THIRD-PARTY-NOTICES-
                                  WebGpuGraphicsCrates.txt (generated by the
                                  gate)
        The archive is written by the WebGpu project's
        WebGpuCratesArchive.targets (the ONE place the writer lives; the
        Graphics project imports it) and holds the vendored crates of
        Rust/vendor and codebrix-webgpu-graphics-<version>/.
    src/CodeBrix.WebPlatform.WebGpu.Animation/
        AnimationCrates.cs        the registration call (WebGpu's first),
                                  the paths, the notices
        AnimationRustCrate.cs     the crate's names
        buildTransitive/...targets  copies webgpu-animation-crates/ into a
                                  consuming project's output folder
        Rust/codebrix-webgpu-animation/
                                  THE ANIMATION CRATE (Cargo.toml, src/, the
                                  WGSL under src/rendering/core/); see THE
                                  ANIMATION CRATE
        Rust/animation-crates/    THE ANIMATION CRATE SET: Cargo.toml (names
                                  kurbo, peniko, harfrust (taken from the
                                  WebGpu package, its master), i_overlay,
                                  usvg, svgtypes and velato; never built into
                                  anything) and Cargo.lock (resolved against
                                  the platform's and the WebGpu set's locks)
        Rust/vendor/              the third-party crates ONLY this package
                                  carries, exactly as crates.io published
                                  them (see VENDORED SNAPSHOTS)
        Rust/vendoring/kurbo-peniko/UPGRADE-README.txt
                                  what is particular to upgrading the set
        Rust/vendoring/i_overlay/UPGRADE-README.txt
                                  what is particular to i_overlay (path
                                  combining)
        Rust/vendoring/usvg/UPGRADE-README.txt
                                  what is particular to usvg (SVG
                                  documents, its text feature)
        Rust/vendoring/velato/UPGRADE-README.txt
                                  what is particular to velato (Lottie)
        Rust/notices/             notices-header-WebGpuAnimationCrates.txt
                                  (hand-written: the vello and Skia material
                                  of the crate) and THIRD-PARTY-NOTICES-
                                  WebGpuAnimationCrates.txt (generated by the
                                  gate)
        The archive is written by the WebGpu project's
        WebGpuCratesArchive.targets and holds the vendored crates of
        Rust/vendor and codebrix-webgpu-animation-<version>/.
    libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker/
        The maintainer tool: the licence and vendoring gate. Not packable.
    tests/<project>.Tests/
        One test project per project above. WebGpu.Tests and Animation.Tests
        each hold the test fonts their crate's text tests read (Fonts/:
        OFL fonts with their OFL.txt, never packed).
    tests/CodeBrix.WebPlatform.WebGpu.Tests.SampleBackend/
        The fixture backend the materialize tests read (never run).
    tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests.GltfReference/
        THE REFERENCE CONVERTER (never packed): the C# glTF-to-model-data
        converter the Graphics crate's glTF loader is checked against, and
        its test model packs under Models/ (TESTING, THE glTF REFERENCE).
    tools/licensing/license-allowlist.json
        The approved licences (the owner's file).
    samples/
        Sample applications, each with its own .slnx, NOT in the root
        solution.
    samples/GraphicsDemo/
        A CodeBrix.WebPlatform application with two named frontend
        applications ("graphics" at /graphics, "animation" at /animation)
        and the developer's own page at "/". It consumes this repository's
        three packages as PACKAGES from nuget.org, never as
        projects, and its build program registers the Graphics and the
        Animation bundles (and through them the WebGpu one, once); both
        applications draw with codebrix-webgpu; animation shows the desktop
        AnimationDemoApp's scene catalogue as far as the animation crate
        reaches, drawn by codebrix-webgpu-animation, and graphics shows the
        desktop model viewer's
        complete scene (the default, its models served as their glTF files
        and read by the crate's loader) and, on buttons, a scene for each
        further feature of codebrix-webgpu-graphics that the viewer does not
        show (its MAINTAINER-README lists them). It
        has its own MAINTAINER-README.txt (building, running, checking it in
        a browser, what is build output).


BUILDING
========
From the repository root:

    dotnet restore CodeBrix.WebPlatform.WebGpu.slnx
    dotnet build   CodeBrix.WebPlatform.WebGpu.slnx

Target framework: net10.0 only. 0 warnings and 0 errors in Debug and Release.
GenerateDocumentationFile is ON in every library, so every public member
carries an XML doc comment; fix CS1591 by writing the comment, never with
<NoWarn>.

THE CRATES ARCHIVE. Rust/vendor and Rust/codebrix-webgpu are NOT embedded
and NOT packed as loose files. The target _CreateWebGpuCratesArchive (in the
WebGpu project file) writes obj/webgpu-crates/webgpu-crates.zip (the
project's intermediate folder; under the artifacts path when a build passes
--artifacts-path) with the task WriteWebGpuCratesArchive of
WebGpuCratesArchive.targets - incrementally: only when a file of
Rust/vendor or Rust/codebrix-webgpu, the crate set's Cargo.lock, the project
file or the task's file is newer than the archive. (Removing a crate makes
no file newer; the lock file changes with every change of the set, which is
why it is an input.) The archive holds the name-version folders at its top
and nothing else: every vendored crate byte for byte, and codebrix-webgpu in
VENDORED FORM - the folder codebrix-webgpu-<version> (name and version from
its Cargo.toml), its files except target/, .cargo/ and Cargo.lock, and a
.cargo-checksum.json GENERATED at that moment ({"files":{path:sha256},
"package":null}, what cargo's directory sources need). THE ARCHIVE IS
DETERMINISTIC: entries in ordinal path order, one fixed time stamp, no file
permissions, so the same files give the same bytes on any machine and
checkout (the platform's build compares the archive's hash to decide whether
to rewrite an application's vendor folder). WHY AN INLINE TASK: MSBuild's
ZipDirectory records file times and the file system's order and cannot add a
generated file; the inline task (RoslynCodeTaskFactory, part of MSBuild, so
no package and no script) can. It compiles against .NET Standard 2.0, so it
uses only what that offers. A committed checksum file was the alternative;
generating it at build time means it can never be stale. With no
Rust/vendor folder the archive holds codebrix-webgpu alone, so that the
project still builds; the tests then skip what needs the vendored crates.
The archive and
Rust/notices/THIRD-PARTY-NOTICES-WebGpuCrates.txt are None items that are
packed under tools/webgpu-crates/ and copied to the output folder as
webgpu-crates/ (so a project reference - the tests - gets them as well); in
a consuming project, the package's buildTransitive targets file does that
copy, with CopyToOutputDirectory IfDifferent - not PreserveNewest, which
would keep the newer archive of a later package when a program moves to an
OLDER version (back from an unpublished build), so that the program would
name one version and carry another. The notices item is taken only when the
file exists (the gate writes it). WebGpuCrates looks for
<application base folder>/webgpu-crates/webgpu-crates.zip: that folder name
is a contract. Rust/vendor and Rust/webgpu-crates/target are in
DefaultItemExcludes, and nothing under Rust/ is a project item.

THE GRAPHICS AND ANIMATION ARCHIVES are written the same way, by the same
task (the Graphics and Animation projects import WebGpuCratesArchive.targets):
obj/webgpu-graphics-crates/webgpu-graphics-crates.zip holds the crates of the
Graphics library's Rust/vendor byte for byte and
codebrix-webgpu-graphics-<version>/ in vendored form;
obj/webgpu-animation-crates/webgpu-animation-crates.zip holds the crates of
the Animation library's Rust/vendor byte for byte and
codebrix-webgpu-animation-<version>/ in vendored form. Each is packed with
its notices under tools/webgpu-graphics-crates/ and
tools/webgpu-animation-crates/, and copied beside a consuming program by that
package's buildTransitive targets (IfDifferent too).

Building the libraries does NOT compile any Rust.

A CHANGED CRATE AT AN UNCHANGED VERSION IS NOT RECOMPILED by a frontend's
cargo target folder that already built it. Every entry of the archives
carries the one fixed time stamp of WriteWebGpuCratesArchive (1 January
1980), so a changed file does not look newer. Cargo also takes a vendored
crate as fixed by its name and version: it recompiles it for a new version,
not for changed source. So after changing codebrix-webgpu,
codebrix-webgpu-graphics or codebrix-webgpu-animation without raising its
version (a preview, a local check), delete that crate's compiled files from
the frontend's target folder (the codebrix-webgpu* entries under
target/<profile>/deps, .fingerprint and build), or the whole target folder,
before building the frontend again.


TESTING
=======
    dotnet test --solution CodeBrix.WebPlatform.WebGpu.slnx

or one project:

    dotnet test --project tests/CodeBrix.WebPlatform.WebGpu.Tests/CodeBrix.WebPlatform.WebGpu.Tests.csproj

THE TEST RUNNER IS Microsoft.Testing.Platform, selected by global.json at the
repo root. Do not delete the "test" section: without it `dotnet test` falls
back to the VSTest bridge, which xUnit v3 no longer supports on this SDK. The
output ends in a "Test run summary:" block. If `dotnet test --solution` ever
reports zero tests, run a test assembly directly and read its counts.

The test projects are xUnit v3 with SilverAssertions. No coverage collector is
referenced. No network is needed.

WebGpu.Tests covers the registration (the bundle's name, package and version,
and that registering again changes nothing), the paths, the messages for a
missing archive and missing notices, and the archive: only name-version
folders at the top, each with its Cargo.toml and .cargo-checksum.json, the
wgpu crates among them; the archive is the vendor folder byte for byte plus
codebrix-webgpu and nothing else; codebrix-webgpu is its source without
build output or lock file, with a checksum file that lists every other file
with its sha256 and no package checksum; the entries are in path order with
one time stamp. The tests that need vendored crates are SKIPPED, with the
reason, when there is no Rust/vendor; the tests that compare with the source
find the repository from their own source file's folder.
GpuMemoryOwnershipTests reads the sources of the three crates and finds every
texture, buffer or query set that is made without an owner that frees it
(GPU MEMORY IS GIVEN BACK, below).

THE REAL-MATERIALIZE TESTS (WebGpu.Tests, folder Materialize/) run the
platform's own PlatformFrontend.MaterializeAsync, as a build program does,
with WebGpuCrates.Register() called, against the REAL platform archive and
this package's real archive. The project references
CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever at the Core pin's
version (its buildTransitive targets put the platform's archive beside the
test assembly) and the fixture backend
tests/CodeBrix.WebPlatform.WebGpu.Tests.SampleBackend (one small controller,
read and never run). The crate set's Cargo.toml is copied beside the test
assembly, and the test frontend names wgpu with exactly the crate set's
`wgpu = ...` line, so a change of the crate set is tested without editing a
test. ONE frontend is materialized in a temporary folder for the whole
collection (MaterializedFrontend); the tests then check:
  - MaterializeResult.CrateBundles reports the "webgpu" bundle with this
    package's id and version, and only the registered bundles;
  - its AddedCrates and SharedCrates partition the archive's crates, wgpu,
    wgpu-types and naga-types are added, every shared crate is one the
    platform's archive holds, and no added crate's name is one the platform
    carries (the strict rule, passed for real);
  - the vendor folder holds wgpu's folder with its .cargo-checksum.json and
    exactly one name-version folder per crate of the two archives, and the
    cargo configuration points at it and keeps cargo offline;
  - registering again changes nothing, and a second Materialize of the
    unchanged set does not rewrite the vendor folder (the stamp);
  - codebrix-webgpu is among the added crates, with its checksum file in the
    vendor folder;
  - `cargo metadata --offline` resolves the frontend from the vendor folder
    alone, codebrix-webgpu included, with glam resolved to bytemuck only
    (none of glam's other optional dependencies is needed - or carried);
    and it resolves ONE codebrix-webplatform-types, a path package (no
    source) whose manifest is the frontend's own
    platform/codebrix-webplatform/types, which codebrix-webgpu depends on -
    the proof of one copy and one timeline registry;
  - `cargo check --offline --target wasm32-unknown-unknown` compiles the
    whole test frontend (Materialize/frontend-main.rs, which uses the public
    API of codebrix-webgpu: two layers, one clock, a named point, the maths,
    a layer's time scale, the tap count, a canvas that idles while paused, a
    decorative canvas, the offscreen target, the key events' code, repeat
    and modifiers, a layer claiming keys through a KeyClaims set it changes
    at run time (one with the browser's shortcuts kept, one without), the
    moves' browser movement under pointer lock, a cancelled pointer, the
    frame's animation-frame timestamp, in a marked block letting graphics
    memory go - a boundary's when_page_hides, GpuOwned, GpuContext::destroy -,
    in a marked block the time before the browser has answered - a boundary's
    pending, WebGpuPending in it and on its own, GpuPending's words -,
    in a marked block the text facility - a font, its metrics and
    character map, shaping, measuring, outlines, rasterising, a glyph atlas
    laying text out into quads, its texture made and its dirty region
    uploaded, a paragraph wrapped, aligned, limited and shrunk to fit and
    its quads -, and in a marked block the
    shared timeline - a clock provider written against
    codebrix_webplatform::timeline registered through
    codebrix_webgpu::timeline, a controlling and a following clock, sound
    cues, and a layer reading frame.timeline and frame.audio_analysis)
    with no warning from the crate or the frontend;
  - `cargo test --offline` runs the crate's own unit tests ON THE HOST, from
    a copy of the codebrix-webgpu folder of the materialized vendor folder
    (what ships), resolved from that vendor folder, with a hand-written
    .cargo/config.toml whose [patch.crates-io] points
    codebrix-webplatform-types at the materialized frontend's copy (ONLY
    that name: an unused patch line makes cargo warn), and with
    CODEBRIX_WEBGPU_TEST_FONTS set to the test fonts beside the test
    assembly (tests/CodeBrix.WebPlatform.WebGpu.Tests/Fonts: Roboto Regular
    and Open Sans, unchanged from the owner's CodeBrix.Platform.Fonts.*
    repositories, each with its OFL.txt); the test checks that the text
    tests ran with them (without the variable those tests look for that
    folder from the crate's place in the repository, and print "SKIPPED:
    no test font" and pass when it is not there). The Graphics and
    Animation tests' host configs carry the same line (their crates reach it
    through codebrix-webgpu).
    The cargo tests are SKIPPED, with the reason, on a machine without cargo
    (or, for the check, without the wasm32 target); nothing needs the
    network, dx, a browser or a container.
COSTS: the one Materialize unpacks both archives (a whole vendor folder) into
the temporary folder; the cargo check (a cold check of the frontend for
wasm32) and the cargo test (a cold host build of the crate's dependencies)
are by far the slowest tests; the cargo metadata run and every other test
take a moment. The whole project stays well under a minute on a
developer machine. The
crate-bundle registry is process-wide: the only bundle any test in the
project registers is this package's own, which is what keeps the tests
independent of their order.

GRAPHICS.TESTS has the same shape for the Graphics package: the registration
(both bundles, WebGpu's first, registering again changes nothing), the paths
and messages, the archive's shape (exactly the Graphics library's Rust/vendor
byte for byte - the glTF crates - plus codebrix-webgpu-graphics-<version>/,
its source without build output or lock file, a checksum file listing every
other file with its sha256 and package null, path order, one time stamp,
none of the WebGpu archive's crates), the
dependency rule and the exact pins, and a REAL Materialize (folder
Materialize/) of a frontend that names codebrix-webgpu-graphics: cargo
metadata resolves it offline, `cargo check --offline --target
wasm32-unknown-unknown` compiles Materialize/frontend-main.rs (a layer that
draws through the GraphicsContext, its resources and its pipeline builder,
and the compile of every built-in shader, a second layer that draws a
sprite batch over lit meshes with a depth texture, under a camera driven by
the orbit controller from the canvas's input, a third that loads models
from model-data bytes and draws instances of them with the model renderer,
and a fourth on the HDR path: an environment from the procedural sky or from
.hdr bytes, image-based lighting, the skybox, an RGBA16Float headless target
and the tone mapper; and animation playback on the model instances - play,
cross-fade and blend, the frame-time and frame-delta updates, a pose edit,
channel sampling; and a fifth layer with the rest - a compute pass that
writes indirect arguments, an indirect dispatch, a render bundle, an indirect
draw, pass timestamps and the GPU timer, an animated texture drawn by the
sprite batch, a query resolve and a buffer clear - with the async checks of
buffer mapping, texture regions, copies and readback, the headless target's
reads, the awaited compute pipeline and bundle, and the context options with
optional_features; and the additions beyond the C# library, each in a block
of its own, marked with BEGIN / END comments or in the layer it extends:
the glTF loader's two steps and a second model sharing a set's textures,
textures from PNG and JPEG bytes put into a loaded model's materials, the
model facts, the per-instance look and node visibility, culling and its
statistics, local lights and shadows, the frame timer, the glow layer,
bloom and particles, multisampling on a canvas frame target and an HDR
target, level of detail, the wave field and open-water waves, the water
surface, frames on a target of their own without a canvas -
begin_frame_on and begin_frame_with_encoder_on -, node extras, the tone
mapper in a viewport, the per-half draw counts, animated model textures,
oriented and near-fading glows, several emitters, lit and stretched
particles, the sun's cascades, and a masked, flowing water surface with
the reflection environment and the cascades' numbers)
with no warning from the crate or the frontend, and `cargo test --offline` runs the graphics crate's unit
tests on the host from the copy in the materialized vendor folder. The same
skip rule as WebGpu.Tests. A new feature of the crate gets its block in
frontend-main.rs, so that the wasm32 check compiles real use of it.
THE glTF REFERENCE. The same materialize test writes a reference folder
first (GltfReferenceFolder.Write of the test-side library
tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests.GltfReference: cases.txt,
the model files of every pack, and one ModelDataWriter blob per case made by
THE REFERENCE CONVERTER - the C# glTF-to-model-data converter on the
CodeBrix.Graphics3D.Gltf2 and CodeBrix.Imaging packages, which follows the
desktop library's loader step for step) and runs the crate's tests with
CODEBRIX_GRAPHICS_TEST_GLTF_REFERENCE=<folder>: src/gltf/reference_tests.rs
loads every model with the Rust loader and compares it with the blob, value
by value - exactly, bit for bit (counts, indices, names, vertices with read
or generated normals and tangents, skins, morph deltas, node matrices,
animation keys, materials, samplers, PNG pixels, the warnings word for
word), with a tolerance only for JPEG pixels (two different decoders).
Without the variable those tests print SKIPPED and pass. The packs: the
GraphicsDemo sample's Models/** (LINKED by the library's project file: move
or rename the sample's model folder and change the link) and the library's
own Models/<pack>/ - Khronos glTF Sample Assets, CC0-1.0 and CC-BY-4.0
only, each pack with SOURCE.txt (commit, date, per model its licence and
attribution), each model with its LICENSE.md and metadata.json, and the
licence texts under LICENSES/ (Models/README.txt is the rule for adding a
pack; .gitattributes marks the packs -text). The Draco variants are kept
to test the refusal. The converter's own tests are in
tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests/GltfReference/. To write a
reference folder by hand:
    CODEBRIX_GLTF_REFERENCE_FOLDER=<folder> dotnet test --project tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests.csproj --filter-method "CodeBrix.WebPlatform.WebGpu.Graphics.Tests.GltfReference.GltfReferenceFolderTests.Write_to_the_folder_named_by_the_environment_variable"
GRAPHICS.TESTS ALSO TESTS THE MODEL-DATA WRITER (folder Models/): golden
bytes of a tiny model, every section, the 16-byte alignment of every section
and every range, every check of the writer and its message, and a round trip
through a small reader that lives in the TEST project only (the library has
no reader: the Rust crate reads). THE FIXTURES: ModelDataFixturesTests
writes three model sets (ModelDataFixtures.cs describes every value they
hold) and compares them byte for byte with the files in the crate's
fixtures/ folder, which the crate's own unit tests read - so the writer and
the Rust reader cannot drift apart. After a deliberate change of the format
or of a fixture, regenerate them by running that test class with the
environment variable CODEBRIX_REGENERATE_FIXTURES=1, then update the Rust
tests (src/models/fixture_tests.rs) to the new values. The fixtures travel in
the crate's archive (they are small), so the materialized crate's own tests
read the same files.

ANIMATION.TESTS has the same shape for the Animation package: the
registration (both bundles, WebGpu's first, registering again changes
nothing), the paths and messages (the notices name the vello and Skia
material, the kurbo and peniko crates, i_overlay, usvg and velato), the archive's shape (exactly the
Animation library's Rust/vendor byte for byte plus
codebrix-webgpu-animation-<version>/ in vendored form, a checksum file
listing every other file with its sha256 and package null, path order, one
time stamp, none of the WebGpu archive's crates), the dependency rule, and
TWO real Materialize runs (folder Materialize/), one after the other in one
fixture because the bundle registry is process-wide:
  - with AnimationCrates.Register() only: the bundles are webgpu then
    webgpu-animation, the Animation bundle adds its crate and its own
    third-party crates and shares nothing, the vendor folder holds one
    folder per crate of the three archives, `cargo metadata --offline`
    resolves codebrix-webgpu-animation with kurbo, peniko, harfrust, i_overlay, usvg and velato from the vendor
    folder and no Graphics crate, `cargo check --offline --target
    wasm32-unknown-unknown` compiles Materialize/frontend-main.rs (a session
    of every basic shape with a gradient fill and a dashed path, easing,
    a colour ramp, a timeline with a marker at a named point, the playback
    controller, text - a registry fed with font bytes, a line with a
    gradient fill, the missing-character choice and report, a measured
    width, the debug overlay, and a session drawn without its background
    into part of the canvas - and a second AnimationLayer drawing peniko brushes and kurbo
    shapes into the VectorScene directly - a sweep gradient, a group with a
    mix mode, a clip - and, in marked blocks, every API added since: from_jpeg,
    a const CubicBezierEasing, the RenderStats timings and counters,
    register_font_with_variations / get_variation_axes, fixed-width strokes on
    a path, a text block's outline and an SVG with vector-effect, the sketch
    helper boiling, OwnershipShape::with_colors, the render options' paint,
    effects, authored layers, blend and opacity, wipes by line and iris,
    stroke sets with tips, anchors, boil and flow, the painting's planning
    and colour, picked colours from a picture, a picture target listed below
    its reader and an application texture, the surface finish, checkpoints,
    a stroke-level transition, the ripple field and caustics, and refraction
    and reflection with every water source, the OffscreenRenderer drawing
    a session into a texture of the application's, the document reports, a
    bool function binding, layer time windows and blend modes, element blend
    modes, the edge detail options, CSS-pixel strokes and the line look in
    them, the cull rectangle and the culled wipe, water that follows its
    layer, point reduction, per-stroke own weights, the GPU timing and a
    live picture, and a size-less SVG symbol drawn once into a texture by
    its natural source and clipped to its document box, and COVERAGE TEXT at
    every level - a text shape's option, a text block's setting, a render's
    override, the VectorScene door with each background choice, a quarter
    turn - and its counters) with no warning from the crate or the frontend, and
    `cargo test --offline` runs the crate's unit tests on the host from the
    copy in the materialized vendor folder;
  - then with GraphicsCrates.Register() as well: the three bundles are
    reported, the vendor folder holds one folder per crate of the four
    archives, and `cargo check` compiles Materialize/frontend-both-main.rs, a
    frontend that names BOTH crates (a Graphics layer under an Animation
    layer) - the proof that an application can pull in either package, or
    both. Only this TEST project references the Graphics project; the
    Animation library never does.
The same skip rule as WebGpu.Tests.

The LibraryChecker tests run the gate's checks on small made-up trees and
the whole gate against this repository (they need cargo, offline).

WHAT THE UNIT TESTS OF codebrix-webgpu COVER, AND WHAT CANNOT BE TESTED ON THE
HOST. The crate's `#[cfg(test)]` tests (run by the materialize test above)
cover its CPU-only logic: the clock (pause, resume, speed, seek, a seek
before the first frame on a running and on a paused clock, the same
tick for every canvas in one animation frame, the change count that wakes
an idling canvas), THE CLOCK ON THE SHARED TIMELINE (src/clock/
timeline_tests.rs, with stand-in clock providers - one moved by hand,
one whose time runs on from the timestamps AND from the moment of each call
as a real one does, both counting their moves (seek_count) or, made so, not
reporting them - and stand-in sound providers: nothing registered is the
frame-time clock bit for bit, following by the timeline's change, the own
speed and pause, a timeline standing still, registration and replacement
while running without a jump, forward and backward jumps as seeks, a
reported move however small as a seek (a sound asked for ahead asked for
again) and no jump without one however large, the size fallback with the
larger of two rates, a trembling timeline that adds nothing up, a time that
is not a number, following turned off, several canvases in one frame; the
controller taking control with only what differs (adopting the timeline's
time when it has not run, nothing called for a timeline that agrees or a
provider registered again, control moving between clocks), its seek before
the first frame forwarded once, its own seek made after a frame's timestamp
showing exactly that time and starting its sounds, forwarding pause, resume,
toggle, seek and speed without applying the speed twice, the newest
controller winning, a dropped controller leaving the timeline alone, a jump
of the controlled timeline; sounds at points once per reaching at the
point's timeline time, started ahead by the lead (also at a low frame rate,
and not stretched by one long interval), stopped by a pause and started
again, seeks forward, back, to a point and while paused, stop cues (a stop
and a play at one point restart the sound, with or without the lead),
stop_cued_sounds and the bounded memory, no sound provider, removed cues,
the analysis passed through, and providers that call back into the clock,
register providers and change the controller from inside their calls), a
layer's OWN TIMELINE (its time scale: identical to the
clock at 1, scaled from 0 before its first frame, no jump when the scale
changes, a seek's and a resume's delta 0) and its keeping and forgetting by
the layer list, WHEN AN IDLING CANVAS DRAWS (idle.rs: the first frame, a size
or ratio change, a layer change or redraw request, a clock change, a request,
a frame not drawn, a loop held back), THE TAP COUNT (taps.rs: the interval,
the distance per kind of pointer, button and kind, a pinch's second finger,
the options), CanvasTarget::offscreen, the IMAGE DECODERS (PNG: every
colour type and bit depth, palette and tRNS, 16-bit keeping the high byte,
an APNG's default image, the size limit; JPEG: baseline, progressive,
greyscale, 4:2:0 at an odd size, and every refusal - CMYK, YCCK, 12-bit,
lossless, arithmetic, hierarchical, oversize, cut short in the header and in
the data; decode_image's sniffing and named refusals - on small JPEG files
in the crate's fixtures/jpeg/, made for the tests from synthetic pixels as
the test file's `//!` says, and PNG files the tests encode themselves), the
pointer events' buttons, button, kind and modifiers, CLAIMED KEYS (input.rs:
KeyClaims by physical code - claim, release, replace, clear -, the browser's
shortcuts kept by default - Ctrl or Meta held, F5, F11, F12 - and counted when
switched off, "Unidentified" never claimed, a press kept from the page when
the canvas keeps it or a layer claims it; renderer.rs: the trait's default
claims nothing; canvas.rs: a key is claimed when any layer claims it, never by
a busy layer), the animation-frame timestamp through a layer's own timeline,
unscaled (layer_time.rs), the named points in time
(reached, since, crossed across pause, speed and seeks), the layer list
(order, add, move, remove) and when a layer is prepared or resized, the
surface size from the displayed size and pixel ratio (beyond the device's
largest texture both sides made smaller by one factor, the aspect kept; the
factor and the CSS size in FrameInfo, and FrameInfo::surface_ratio), the
canvas's own keys not kept with Alt, Ctrl or Meta held, the drag deltas (each
pointer id on its own), the wheel units, the keys the canvas keeps, the
renderer handle, the messages, the maths order (glam applies the right-hand
matrix first; the camera module projects into depth 0..1), and the queues
of the shared error handler (every subscriber sees every error in order,
taking from one leaves the others', a late subscriber sees only later
errors, a dropped subscription ends, the capacity and its count, the shared
lost reason), FREEING WHAT IS DROPPED (gpu_memory.rs, with a stand-in
resource that counts: freed once, not before the list is worked off, by the
last holder only, not after destroy or when left to the browser), and WHAT A
PAGE DOES WHEN IT IS HIDDEN AND SHOWN (page_life.rs: nothing by default, the
device released and the content made anew once, the reload, the strongest
wish of several boundaries, a wish that outlives the last of them). The installation itself (once per device, through a registry
of the page's devices) needs a device and is proved in the browser (the
"Sprites" scene's check). THE TEXT FACILITY (src/text/tests.rs with the
test fonts; src/text/tests_atlas.rs with none): reading a font and its
refusals, the metrics (Roboto's line), the character map and the missing
characters without shaping, shaping - kerning on and off with Roboto's
values (the ones the Animation crate's tests hold too), a ligature as one
cluster, UTF-8 byte offsets, letter spacing, the .notdef glyph and its
advance, a right-to-left line in drawing order -, measuring several lines,
outlines in font units, a real glyph rasterised, and laying text out
through the atlas (whole-pixel quads, one glyph per size and subpixel step,
.notdef drawn when it has ink and reported either way, baselines of several
lines); PARAGRAPHS (src/text/tests_paragraph.rs, the test fonts; expected
widths from shape_text of the same font): the wrap points, a word wider
than the box broken inside itself, the spaces at a break, \n and \r\n,
each alignment's offsets, alignment without a width, break-anywhere, the
line and height limits and what they cut, shrink to fit (the largest size,
1/64 pixel more does not fit, the bounds), an empty text, a width of zero or
NaN, a right-to-left line and missing characters, and that the exact glyph
positions and the atlas quads describe the same layout; without a font: the shelf packer, coverage of outlines made in the
test (a square, a hole, overlapping contours, an open contour, a half-pixel
offset), the three texel formats, dirty regions, growth that moves nothing,
the refusals and their messages, the size key, a bitmap of the caller's own
(insert_bitmap: placed, dirty, not counted, refused when full). The upload helpers need a
device: they are compiled by the materialize test's wasm32 check and run by
the GraphicsDemo "Text" scene in a browser. Whatever
needs a browser cannot run on the host: there is no canvas surface outside a
browser build (the crate compiles for the host with a stub that says so),
no requestAnimationFrame, no adapter. Those parts are proved by the
GraphicsDemo sample in headless Chrome (its MAINTAINER-README.txt says how).

WHAT THE UNIT TESTS OF codebrix-webgpu-graphics COVER: Color4 (hex, bytes,
packing, lerp), the error and exception messages, a pass's target (the one
given, else the frame's own - begin_frame_on's or a canvas frame's - and the
refusal without either), the C# defaults of every
options struct, the buffer write checks (alignment, overrun, padding), the
factories' usage rules, texture formats, the full mip chain length and the CPU
box filter, sampler presets, binding-layout entries and their `with_*`
changes, the blend/depth/cull presets, vertex layouts (offsets, locations,
strides), the one-shot future behind async readback, the shader diagnostics, and
who holds a texture's or a buffer's memory (internal/held_memory.rs, with a
stand-in resource: what is made from it keeps it, knowing it does not),
the remaining parts (the animated texture's frame index in every loop mode, its durations,
storage choice and premultiply; texture regions and the 256-byte row packing;
the indirect, clear and query-set checks; the GPU timer's milliseconds; the
context options' feature choice),
the device errors as GraphicsErrors, RectangleF, the sprite batch's CPU half
(texture coordinates of a region, runs that break only on a new texture and
never on a shape, drawing order, rotation about an origin, the transform
stack, every shape's geometry and C#'s segment rule, the quad indices, the
C# defaults of its options), the camera (C#'s CameraTests ported: the
target in the middle, depth 0..1, orthographic sizes; a degenerate camera),
the orbit camera's clamps, the ORBIT CONTROLLER (auto-orbit from the frame
time and its stop on a drag, a rightward drag lowering the yaw - the scene
following the pointer -, the pitch and distance limits, with_limits and
negative pitch limits, wheel steps, a pinch that zooms without orbiting, one
finger after a pinch; PANNING by button, Shift, pen and two fingers, the mode
switching mid-drag, the bounds, the content following the pointer checked
through world_to_canvas in both projections; frame_box; the orthographic
zoom - wheel, pinch, limits, the application's own height, pan after zoom,
perspective unchanged), world_to_canvas and canvas_to_ray round trips and
the ray-box tests (drawing3d/ray.rs), the mesh primitives
(C#'s MeshShapesTests ported: counts, bounds, outward winding; transformed,
combine), the mesh checks, the lit material's defaults, translucency, alpha
parameter and texture-transform rows, the mesh renderer's CPU half
(mirroring, instance data and its normal matrix, consecutive draws merged,
mirrored runs apart, the frame uniforms), the scene lighting's defaults,
the MODEL DATA READER on the .NET writer's fixture blobs (every value of
every section, the shared texture, the derived node order, draw items,
morph-weight and palette layout and rest-pose matrices) and on damaged data
(its messages), the model types' defaults, ModelVertex's layout, the PBR
renderer's CPU half (frame uniforms with the lights in C#'s order, material
uniforms and texture-transform rows, material features, morph-delta packing,
mirroring runs, shader sRGB encoding by format), ANIMATION PLAYBACK (C#'s
AnimationSamplingTests and AnimationPlayerTests ported with C#'s test model
and values - STEP, LINEAR and CUBICSPLINE keys, slerp on the shorter arc, the
key cursor against a plain search, loop / once / ping-pong, pause, speed,
seeks, cross-fade weights, layered and weighted blending with the quaternion
hemisphere correction, morph-weight channels, stopping to the rest pose, the
finished clips, the state limit - plus the frame-time update through pause,
speed and seeks; the C# tests load their model on a GPU, the Rust tests make
the same nodes and clips as data, since the player needs no GPU),
and the shaders: the PBR source is one constant per feature followed by the
body, MIRRORED changes nothing, every variant is listed once, no variant
declares an array of matrices (the C# library's guard), the bakers start with
their common part, the tone map has its three named curves. And the
additions beyond the C# library, each beside its code: the GLTF LOADER
(src/gltf/: the .glb container, data: URIs, percent escapes and address
joining, .NET's arithmetic in numerics.rs, strips and fans, generated
normals and tangents, texture format sniffing and reduction, the three
packagings, every refusal by name, damaged documents with every byte
changed or cut short - never a panic -, materials and extensions, texture
and vertex sharing, skins, animation packing, the upload plan of
GltfModelSet::create_models; and the reference comparison above), the model
facts, the translucent sort that follows skins and morphs, the per-instance
look and node visibility, update_to_since_zero and the per-player clip
limit, CULLING (the bounds grown at load: models/model_bounds_tests.rs; the
volume test: visibility/), two-pass double-sided parts, LOCAL LIGHTS AND
SHADOWS (falloff, cone, importance and choice, the light views and their
volumes, the bias numbers, the shadow passes of each pair), MULTISAMPLING
(the buffer plans, the pipeline check), LEVEL OF DETAIL (the choice, bands,
hysteresis and culling: models/lod_tests.rs; the dither arithmetic, checked
against the WGSL copies in pbr_body.wgsl and shadow_depth.wgsl), the
EFFECTS (the frame timer's arithmetic, the glow layer's packing, bloom's
chain and bright pass, the particles' spawning and stepping, mirrored in
effects/particle_math.rs), and WATER (water/tests.rs and
water/tests_surface.rs: the wave field's CPU twin, its stability rule,
drops, wakes, rain, masks and stirring, the open-water waves, the water
surface's uniform record and its CPU twins; water/tests_shape_flow.rs: the
mask, the flow, the reflection environment and the cascades on the water).
What needs a
browser - creating anything on a device, compiling, drawing, readback - is
proved in the GraphicsDemo sample's scenes in headless Chrome ("Shaders",
"Textured quad", the Viewer and the feature demos; its MAINTAINER-README.txt
says how).


THE MAINTAINER TOOL
===================
libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker (assembly LibraryChecker) is
this repository's licence and vendoring gate, ported from
CodeBrix.WebPlatform's tool and reduced to what this repository holds. It
finds the repository root by the .slnx and the allowlist. Its check groups:

    no-node    nothing of ours uses Node.js
    vendor     Rust/vendor holds exactly the crates the crate set derives,
               every file as its checksum file records it, and THE
               MASTER-COPY RULE: every crate IDENTICAL TO ITS MASTER where an
               upstream package (the platform) provides its name - the same
               version and the same .cargo-checksum.json as the platform's
               copy, also where that copy differs from what crates.io
               published (a patched crate) - and AS CRATES.IO PUBLISHED IT
               only where none does (its checksum file records the package
               checksum the lock records); the Graphics and the Animation
               library's Rust/vendor each hold exactly their crate set's OWN
               crates (its lock minus what the WebGpu package or the
               platform carries), every one as crates.io published it; git
               ignores no file of the three vendor trees; no GitHub workflow
               files outside them
    platform   THE STRICT RULE against the platform's archive (from the
               FrontendBuilder package at the Core pin's version); and for
               the Graphics and the Animation crate sets: every crate one
               shares is at its MASTER's version with its master's checksum
               (the platform's copy where the platform provides the name,
               else the WebGpu package's), and every crate it vendors is a
               name neither of them carries in any version; and the two bundles
               side by side (an application may register both): no crate is
               vendored by both packages in another version or with other
               content (the same crate in both is listed as a note)
    platform   ALSO THE FAMILY RULE: Graphics and Animation import the
               exact-pin target and pin the WebGpu project, never a WebGpu
               package
    first-party
               codebrix-webgpu, codebrix-webgpu-graphics and
               codebrix-webgpu-animation are ours (license Apache-2.0,
               publish = false, a name no third-party crate has), and every
               dependency is at an EXACT version the vendored or the
               platform's crates carry (the Graphics and Animation crates may
               also name codebrix-webgpu, at its own version, and each the
               crates its own vendor folder holds; and any of them the
               platform's own shared crates, codebrix-webplatform-types and
               codebrix-webplatform, at EXACTLY the version their manifests
               have in the referenced FrontendBuilder - never by path); they are
               exempt from the licence audit and absent from the generated
               third-party notices (that is what "ours" means); and THE
               WEB-SYS FEATURES (WebSysFeaturesCheck): a report, per
               first-party crate and per vendored crate that names web-sys
               features, of which of its features carry declarations the
               platform's patched web-sys releases (the referenced
               FrontendBuilder's PlatformCrates.ReleasedWebSysFeatures),
               failing only where one of our crates or crate sets USES the
               --cfg=web_sys_unstable_apis switch (a cfg in Rust, rustflags in
               a manifest or cargo configuration; a comment naming it is not
               a use)
    dependency-rule
               Graphics and Animation, as projects and as crates, both depend
               on WebGpu (the project reference; codebrix-webgpu in the
               crate's [dependencies]) and never name each other (no
               reference, no crate name, no Rust name in the sources)
    licenses   every vendored crate, and the crates compiled into a wasm32
               application, against the allowlist; bundled files scanned;
               the same for the Graphics and the Animation crate sets, each
               audited offline in a temporary copy whose vendor folder merges
               its own crates with the shared ones (cargo cannot resolve it
               from its own vendor folder alone)
    notices    THIRD-PARTY-NOTICES-WebGpuCrates.txt is the header plus what
               the audit produces; `notices --write` regenerates it, and
               THIRD-PARTY-NOTICES-WebGpuGraphicsCrates.txt and
               THIRD-PARTY-NOTICES-WebGpuAnimationCrates.txt the same way
               from their own headers and each package's OWN crates. The
               Graphics header has the crate's own-code statement, its four
               entries (the three tone-mapping functions, with the MIT text,
               and the .hdr decoder's source) and the glTF crates' part, and
               the Graphics project packs the file; the Animation header has
               the vello and Skia entries (Skia's licence
               text verbatim) and points at the WebGpu package's notices
               for the text crates, and the Animation project packs the
               file; the WebGpu header has the text crates' entries
               (harfrust's Unicode data with the Unicode License V3 text
               verbatim, HarfBuzz, read-fonts' Adobe Glyph List kept off,
               ab_glyph_rasterizer's font-rs and stb_truetype sources:
               WebGpuNoticesCheck).
               The GraphicsDemo sample's notices name every model,
               panorama and font pack (Models/, Environments/ and Fonts/ of
               GraphicsDemo.Assets; a font's licence file is its original
               OFL.txt),
               its licence file and its files - except the packs that are
               the owner's own work, named one by one in
               SampleNoticesCheck.OwnersOwnPacks (today crystals-and-avian,
               the Avian): his rule is that his own work needs no
               provenance, attribution or notice, so the check demands
               neither a licence file nor an entry for them and lists them
               as notes. Add a pack there only on the owner's word

Run it before every commit that touches the crate set, the vendor tree, the
first-party crate, the notices or the Core pin:

    dotnet run --project libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker
    dotnet run --project libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker -- <group>
    dotnet run --project libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker -- notices --write
    dotnet run --project libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker -- revendor --plan [webgpu|graphics|animation]
    dotnet run --project libs/CodeBrix.WebPlatform.WebGpu.LibraryChecker -- revendor [webgpu|graphics|animation] [--update]

The checks run cargo offline (they build nothing). Exit code 0 when every
check passes, 1 when one fails, 2 for a usage error.

`revendor` re-takes the vendored crates under THE MASTER-COPY RULE (the
owner's, for every CodeBrix.WebPlatform.* repository; VENDORED SNAPSHOTS): a
crate an upstream package provides is taken from THAT package's crates - its
MASTER copy, the copy of the furthest-upstream package that provides the
name - and NEVER from crates.io; only crates no upstream package provides
are fetched from crates.io. The chain here: the WebGpu package depends on
the platform, so its masters are the platform's crates (the archive the
referenced FrontendBuilder copies beside the tool, frontend-crates/
platform-crates.zip, the release the Core pin names); the Graphics and the
Animation packages depend on the WebGpu package, so their masters are the
platform's crates first and then the WebGpu package's (its vendor folder,
src/CodeBrix.WebPlatform.WebGpu/Rust/vendor, which its archive is written
from). `revendor webgpu`, `revendor graphics` or `revendor animation` takes
one set; `revendor` with no name takes all three in that order, so that
Graphics and Animation take the WebGpu package's crates as just re-vendored.
The WebGpu vendor folder keeps private, byte-for-byte copies of the
platform's crates (the repository is self-contained); the Graphics and the
Animation vendor folders hold only the crates no master provides. cargo
alone cannot do that (`cargo vendor` downloads every crate of a lock), so
each set is re-vendored in scratch folders outside the repository, with a
cargo home folder of its own:
  1. the masters are unpacked; a copy of the crate set's Cargo.toml and src/
     gets, in its cargo configuration, a [patch.crates-io] table that names
     every master crate by path, and as its lock the set's current Cargo.lock
     without the master crates' entries;
  2. `cargo update --workspace` resolves (from the crates.io index only: no
     crate is downloaded). A crate of a name an upstream package provides
     that cargo would still take from crates.io (a requirement the master's
     version does not meet) STOPS the run here, before anything is
     downloaded, naming the crate, what needs it and what the master
     carries;
  3. `cargo vendor --locked --versioned-dirs` downloads the crates no master
     provides, and only those (the scratch cargo home's download cache is
     checked);
  4. a second copy of the set, whose cargo configuration replaces crates.io
     with one directory source (the masters and the downloaded crates),
     resolves OFFLINE the lock that is kept (every crate a crates.io entry,
     with the checksum its checksum file records); it must hold exactly the
     crates of step 2;
  5. the vendor folder is brought in step: every crate folder already
     identical to its source (the master's folder, byte for byte, or the
     downloaded one) is left untouched, any other is replaced, folders no
     longer needed are removed - in the Graphics and Animation folders also
     a crate that an upstream package now provides (A CRATE THAT MOVES
     UPSTREAM leaves the downstream vendor folder and is taken from its
     master); the set's Cargo.lock is rewritten only when it differs.
It prints, per set, where each crate came from, what was downloaded and what
changed; a run that changes nothing leaves git status clean. By default the
crates no master provides keep their locked versions while they still meet
the requirements; `--update` lets them move to their newest compatible
versions (then compare the new lock with the old one: only the intended
entries may differ). The master crates are always the masters' versions.
`revendor --plan` prints, from the current locks and without running cargo
or changing anything, which crates would come from which master and which
from crates.io - run it before a revendor (for Graphics and Animation it
reads the WebGpu vendor folder as it is: run it again after re-vendoring the
WebGpu set). WHEN AN UPSTREAM PACKAGE CARRIES A CHANGED CRATE (a new
platform release moved one, or the platform carries a patched copy whose
checksum differs from crates.io's): the next revendor copies it from the
master, and the gate accepts it because it is identical to its master.


PACKAGING AND PUBLISHING
========================
GeneratePackageOnBuild is true in every library, so every build emits fresh
.nupkg files (under bin/<Configuration>/, or the artifacts path's package
folder).

Versioning is the CodeBrix date-stamped scheme, computed in each csproj from
System.DateTime.UtcNow as 1.<years-since-base>.<day-of-year>.<minute-of-day>.
It is monotonically increasing but is NOT SemVer. Two builds inside the same
UTC minute produce the SAME version - never publish two packages from one
minute. Do not replace the version block with a literal <Version>.
WebGpuCrates reads the package version it registers FROM THE ASSEMBLY (the
informational version, without build metadata, written as NuGet writes a
package version), so the bundle always names the real package version.

Publish the three packages from ONE build, after the Core they pin is on
nuget.org. Check that the .nupkg files carry the same version.

What ships inside each nupkg:
    the assembly and its XML documentation
    icon-codebrix-128.png    (PackageIcon)
    README.md                (PackageReadmeFile)
    AGENT-README.txt         (the consumer guide, shared, from the repo root)
    THIRD-PARTY-NOTICES.txt  (the ROOT file - see NOTICES)
  and, in the WebGpu package:
    tools/webgpu-crates/webgpu-crates.zip   (vendored crates + codebrix-webgpu)
    tools/webgpu-crates/THIRD-PARTY-NOTICES-WebGpuCrates.txt
    buildTransitive/CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever.targets
  and, in the Graphics package:
    tools/webgpu-graphics-crates/webgpu-graphics-crates.zip
                                            (its own vendored crates +
                                             codebrix-webgpu-graphics)
    tools/webgpu-graphics-crates/THIRD-PARTY-NOTICES-WebGpuGraphicsCrates.txt
    buildTransitive/CodeBrix.WebPlatform.WebGpu.Graphics.ApacheLicenseForever.targets
  and, in the Animation package:
    tools/webgpu-animation-crates/webgpu-animation-crates.zip
                                            (its own vendored crates +
                                             codebrix-webgpu-animation)
    tools/webgpu-animation-crates/THIRD-PARTY-NOTICES-WebGpuAnimationCrates.txt
    buildTransitive/CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever.targets
The folder names webgpu-crates/, webgpu-graphics-crates/ and
webgpu-animation-crates/ are a contract
(the registration calls open the archives there). Look in each nuspec: Core
"[x]", and in Graphics and Animation the WebGpu package "[same version]".

Never publish a WebGpu package built without its crates or without the
generated notices: run the gate first, and look inside the .nupkg.
Jeremy publishes.


VENDORED SNAPSHOTS
==================
Rust/vendor holds point-in-time snapshots of crates (`cargo vendor
--versioned-dirs` form, each folder with its .cargo-checksum.json): every
crate the platform provides as a byte-for-byte copy of the platform's (its
MASTER copy), every other crate exactly as crates.io published it. They are
never edited:
  - cargo records a checksum for every file and refuses to build from a
    crate whose files no longer match;
  - the gate's vendor check reports any modified, missing or added file.
ONE MASTER DIFFERS FROM crates.io: the platform's web-sys, which the platform
patches by rule (lines `#[cfg(web_sys_unstable_apis)]` removed in front of
the declarations that only add; its MAINTAINER-README, THE PLATFORM
CRATE PATCHED BY RULE: web-sys), and every file the patch changed begins with the
platform's notice of the change (Apache-2.0 section 4(b); the licence elected
for web-sys is Apache-2.0, whose text, LICENSE-APACHE, stays in the crate).
Here it is a master like any other - taken by the revendor, never edited,
notices included, checked identical to the platform's copy - and the WebGpu
package's notices header says it is modified and that the notices and the
licence text travel with it. A crate of ours that needs a
released declaration names its web-sys feature; none ever sets the switch
(the first-party group's web-sys report). After a platform release changes
web-sys's content under the same version, delete web-sys's compiled files
from any Rust target/ folder you build in by hand (`cargo clean -p web-sys`):
cargo does not recompile a vendored crate whose content changed under its
version (the platform's Materialize does that for frontends).
Do not put notes or patches inside a vendored crate folder. What we know
about wgpu lives in Rust/vendoring/wgpu/UPGRADE-README.txt instead; read it
before changing the crate set.

THE MASTER-COPY RULE (the owner's, for every CodeBrix.WebPlatform.*
repository): if package C depends on package B, B's crates are the master
copies of those crates for C; if B depends on package A, A's copy of a crate
A provides is the master for B and for C. Here: the platform's crates are
the masters of all three packages; the WebGpu package's crates are the
masters of the Graphics and the Animation packages (for every crate the
platform does not provide). A crate an upstream package provides is NEVER
taken from crates.io, by a revendor or by hand, and the gate checks it
against its master, not against crates.io (THE MAINTAINER TOOL). Keeping
private copies of the masters in a vendor folder is fine (the WebGpu package
does, so that the repository is self-contained); the Graphics and Animation
packages keep none (their bundles hold only what they add). A package of the
family that builds on these treats their crates as its masters in the same
way, taking each from that package's crate archive.

THE CRATE SET decides the crates: Rust/webgpu-crates/Cargo.toml names wgpu, at
an exact version, with default features off and the features a WebGPU-only
browser build needs; its Cargo.lock fixes the versions, resolved against the
platform's crates (its masters) so that every shared crate is the platform's,
at the platform's version. EVERY crate the lock names is vendored (what `cargo
vendor --locked --versioned-dirs` writes for it): more than a browser build
compiles, because a consumer's frontend resolves its own lock offline for
every target and fails when one of them is missing. The UPGRADE-README says
exactly how the set is derived and why; the generated notices say which crates
are compiled into an application and which are only carried. Adding a crate or
a feature is a new crate set: the owner approves it first, and the licence
files inside every new crate are READ before it comes in.

ALL the crates of the set are vendored here, also those the platform
carries: this repository is self-contained, and those are byte-for-byte
copies of the platform's (their masters; a revendor takes them from the
platform's archive, and the gate keeps them identical to it). In an
application's vendor folder cargo keeps one copy of each.

THE CRATES CHOSEN BY NAME: wgpu (its features in the crate set's comment),
glam (the maths of codebrix-webgpu; default features plus bytemuck, its
other optional dependencies off and not vendored), png (PNG files for
codebrix-webgpu's decode_png, with its tree - flate2, both miniz_oxide
versions, crc32fast, adler2, simd-adler32 and zlib-rs are the platform's
crates (their master is the platform's copy), png and fdeflate this set's
own; zlib-rs carried but not compiled, the test PDF it carries) and zune-jpeg (JPEG files for
decode_jpeg; DEFAULT FEATURES OFF, `std` on; it brings zune-core), harfrust
(fonts and text shaping for codebrix-webgpu's text facility - and the
Animation crate's text -, default features, with read-fonts and font-types;
moved here from the Animation package's set by the owner's ruling that fonts
and text live in the WebGpu core package; its Unicode data needs the Unicode
License V3 text in the notices header) and ab_glyph_rasterizer (the glyph
rasteriser of the text facility, default features, its optional `libm`
OFF). Each has an UPGRADE-README.txt under Rust/vendoring/.

THE SECOND CRATE SET: THE ANIMATION PACKAGE'S. src/CodeBrix.WebPlatform.WebGpu
.Animation/Rust/animation-crates/Cargo.toml names kurbo, peniko, harfrust,
i_overlay, usvg, svgtypes and velato (exact versions, default features;
harfrust - with read-fonts and font-types - is a crate the WebGpu package
provides, so it is taken from there and is not in this set's vendor folder);
its
Cargo.lock is resolved against its masters - the platform's crates, then the
WebGpu package's - so that every crate it shares with them is its master, at
the master's exact version. Its vendor folder
(src/CodeBrix.WebPlatform.WebGpu.Animation/Rust/vendor) holds ONLY THE CRATES
THE PACKAGE ADDS - the lock's crates that neither the platform nor the WebGpu
package carries - because the Graphics and Animation bundles hold only what
they add (the owner's rule). That is the one difference from the WebGpu set
(and the Graphics set below is built the same way): the folder cannot resolve
the set by itself, so the gate builds a merged source for cargo (MAINTAINER
TOOL, licenses), as an application's vendor folder is after Materialize. The
same rules otherwise: exactly as crates.io published them, never edited, every
new crate's licence files read before it comes in, the owner approves every
new crate. Rust/vendoring/kurbo-peniko/UPGRADE-README.txt says how the set is
derived and re-derived (harfrust's notes are the WebGpu package's,
src/CodeBrix.WebPlatform.WebGpu/Rust/vendoring/harfrust/UPGRADE-README.txt);
Rust/vendoring/i_overlay/UPGRADE-README.txt what is particular to
i_overlay (two crates without a licence file, libm compiled in, how the crate
uses it). The set also names usvg (default features off, its `text` feature
on) and svgtypes at the version usvg brings;
Rust/vendoring/usvg/UPGRADE-README.txt says what is particular to them (the
public-domain test font fontdb carries, the ids usvg clears inside <use>d
content, how the crate uses usvg). And it names velato (DEFAULT FEATURES OFF);
Rust/vendoring/velato/UPGRADE-README.txt says what is particular to it
(default features off, its panics and the crate's pass in front of them).

THE THIRD CRATE SET: THE GRAPHICS PACKAGE'S. src/CodeBrix.WebPlatform.WebGpu
.Graphics/Rust/graphics-crates/Cargo.toml names gltf (approved by the owner
by name; DEFAULT FEATURES OFF - its `import` feature reads files and decodes
images through the `image` crate, and is never turned on - with the
features the crate's glTF loader reads, listed in that file's comment, and
the same line in the Graphics crate's Cargo.toml). It is resolved and
vendored exactly as the Animation set: its lock against its masters (the
platform's crates, then the WebGpu package's), its vendor folder
(src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/vendor) holding ONLY the
crates the package adds (gltf, gltf-json, gltf-derive, lazy_static,
inflections); everything else gltf uses (serde, serde_json - whose
`raw_value` feature gltf-json switches on, a feature and not a crate -,
byteorder, proc-macro2, quote, syn and the rest) is the platform's, at its
version. gltf-derive is a procedural macro (build time only). inflections
carries a documentation deploy script of its author: part of the crate as
published, never run, never deleted. Rust/vendoring/gltf/UPGRADE-README.txt
says how the set is derived and what is particular to gltf. The Graphics
and the Animation sets never share a crate at different versions or
contents (the gate's platform group).

UPGRADING A VENDORED LIBRARY (the generic procedure every UPGRADE-README.txt
under Rust/vendoring/ points at; each file holds what is particular to its
library):
  1. The owner approves a new crate, a new feature or a new crate set
     first. Only stable releases from crates.io, never the upstream
     repository; take the latest release when upgrading.
  2. Read the release notes of every version in between, and the new
     version's Cargo.toml (its features and dependencies, its minimum Rust
     version against the host tools' toolchain). Keep the crate set's
     comment true.
  3. Change the exact version (`=x.y.z`) in the crate set's Cargo.toml and
     in every first-party crate that names the library.
  4. Re-vendor AGAINST THE MASTERS: `LibraryChecker revendor --plan`, then
     `LibraryChecker revendor` (THE MAINTAINER TOOL; Rust/vendoring/wgpu/
     UPGRADE-README.txt, THE LOCK IS RESOLVED AGAINST THE PLATFORM'S LOCK,
     and the gltf and kurbo-peniko notes, THE LOCK IS RESOLVED AGAINST ITS
     MASTERS, have the steps). It seeds the resolve with the set's current
     Cargo.lock, so only the intended entries move; compare the new lock
     with the old one. After a change of the WebGpu set, re-vendor the
     Graphics and Animation sets too (`revendor` with no package name does
     all three in order).
  5. Nothing else: the revendor replaces only the crate folders that
     changed in the package's Rust/vendor (the Graphics and Animation
     folders: only the crates no upstream package provides) and the set's
     Cargo.lock. Never edit a vendored file.
  6. READ THE LICENCE FILES inside every crate new to the lock, not only its
     declared licence; a licence that is not approved goes to the owner.
  7. Bump the version of every first-party crate whose dependency moved
     (THE FIRST-PARTY CRATE, ITS VERSION).
  8. Run the gate (`LibraryChecker`) and regenerate the notices
     (`LibraryChecker notices --write`); read the difference. Then the
     tests of the touched packages (the materialize tests build and test the
     crates offline from the vendored folders) and the GraphicsDemo sample's
     scenes that use the library, in a browser.


THE FIRST-PARTY CRATE
=====================
Rust/codebrix-webgpu is the crate `codebrix-webgpu`, written here: the WebGPU
context that owns or shares the device (with the device's ONE uncaptured-error
handler and its subscriptions), ONE canvas host component (frame
loop, input, layers, the host's clear, the surface configuration and the
blending convention), the clock with pause, speed, seek and named points in
time - following the platform's shared timeline when a clock provider is
registered, with one clock the application may make its controller, and
sounds started at named points and analysis read through a registered sound
provider (src/clock.rs, src/sound_cues.rs) -, the "WebGPU is not available"
result and message, the standard text for the time before the browser has
answered (src/pending.rs), glam's maths
re-exported under its own names, and PNG and JPEG decoding (src/images/:
decode_png through png, decode_jpeg through zune-jpeg, decode_image picking
one by the first bytes - separate functions, so that an application carries
only the decoder it calls; the PNG code moved here unchanged from the
Animation crate), and TEXT (src/text/, not in C#: Font from bytes - never a
system font, no fallback font -, shape_text through harfrust, measure_text,
glyph_outline, rasterize_glyph / rasterize_outline through
ab_glyph_rasterizer, GlyphAtlas with layout_text - strings as quads with
their metrics, the subpixel policy and the size key in src/text/mod.rs - and
insert_bitmap (a bitmap the caller rasterised, kept under the caller's own key:
how the Animation crate's coverage text packs the glyphs of its own font faces),
the paragraph layout in src/text/paragraph.rs (layout_paragraph: word wrap
measured by reshaping each candidate line, alignment, line and height
limits; fit_paragraph by halving to 1/64 pixel; GlyphAtlas::paragraph_quads;
TextAlign and LineEnd are #[non_exhaustive] so that Justify can come
without breaking callers), and two optional wgpu upload helpers in src/text/atlas_upload.rs; separate
functions and files, so that unused parts are dropped; nothing but the
upload helpers needs a GPU). Graphics and Animation build on it. The consumer's view of
it is in AGENT-README.txt.

  - NOT ON crates.io. It travels only inside webgpu-crates.zip, in vendored
    form (THE CRATES ARCHIVE above), and reaches a frontend through
    Materialize; the frontend names it like any crate. In
    CrateMode.ApplicationAddsCrates it reaches a frontend the same way (the
    platform unpacks the bundles in both modes).
  - OURS: Apache-2.0 under the repository's LICENSE, publish = false. It is
    not third-party: no notices entry, no licence audit (the gate's
    first-party group checks the manifest instead).
  - EVERY DEPENDENCY AT AN EXACT VERSION that the vendored or the platform's
    crates carry (the gate checks it): dioxus, web-sys and wasm-bindgen are
    the PLATFORM's (dioxus is its =0.7.10 line today), wgpu, glam, png,
    zune-jpeg, harfrust and ab_glyph_rasterizer the crate set's.
  - THE PLATFORM'S TYPES CRATE. codebrix-webgpu names
    codebrix-webplatform-types (the browser-free part of the platform's
    shared crate; its `timeline` module holds the clock and sound provider
    traits and their registry, its `attach` module the wait for a page that
    arrived already drawn) BY NAME, at EXACTLY the [package] version of
    types/Cargo.toml in the FrontendBuilder of the Core pin, on one line -
    never by path, never vendored, never in a crate set or the archive. In
    a frontend it resolves through the [patch.crates-io] table the
    platform's Materialize writes into every frontend's .cargo/config.toml
    (to that frontend's own platform/codebrix-webplatform/types): one copy,
    one registry. The gate's first-party group checks the version against
    the referenced FrontendBuilder (PlatformRelease.SharedCrateVersions). A
    new Core pin whose types crate has another version means changing that
    line (and the crate's own version). The crate re-exports the timeline as
    codebrix_webgpu::timeline (and AnalysisRequest, AudioAnalysis at the
    root). The crate NEVER names a sound library or any package that
    implements the providers: it only looks them up.
  - THE INPUT (src/input.rs, src/canvas.rs): the canvas host reads Dioxus's
    events and hands every layer a CanvasInput. What Dioxus's event data has
    no accessor for is read from the browser's own event, downcast from it
    (event.data().downcast::<web_sys::PointerEvent>(): movementX and
    movementY - web-sys features MouseEvent and PointerEvent), and the lock
    from the document (pointerLockElement). A pointercancel is a PointerUp
    with `cancelled: true`, NOT a variant of its own: an added variant breaks
    every match that names the variants without a `_` arm (the guide tells
    consumers to match every variant with `..`, so such matches exist), an
    added field breaks only code that names every field of PointerUp or
    builds one. KEY CLAIMS: the keydown handler asks every layer's
    CanvasRenderer::claims_key (default false) before it hands the press on,
    and prevents the default action when one claims it or the key is one the
    canvas always keeps (arrows, space - not with Alt, Ctrl or Meta held, so
    that Alt+Left stays the browser's Back; Shift does not count); KeyClaims is the browser-free set a
    layer answers from, with the browser-shortcut rule (Ctrl / Meta held,
    F5, F11, F12). WHEEL CLAIMS: the wheel handler asks every layer's
    CanvasRenderer::claims_wheel (default TRUE, so that a canvas whose layers
    do not answer keeps every turn from the page, as before the method
    existed; a busy layer counts as claiming) and prevents the default only
    when one claims it; the Wheel event carries the pointer's element
    coordinates and the modifiers (added fields, a minor version). Dioxus
    registers the wheel listener on the application's root element, not on
    the window or the body, so Chrome does not make it passive and
    prevent_default takes effect. FrameInfo::timestamp_ms is the frame loop's
    requestAnimationFrame argument as it is (also through a layer's time
    scale). THE SURFACE'S SIZE (src/sizing.rs): a surface beyond the device's
    max_texture_dimension_2d is made smaller by ONE factor on both sides
    (never each side cut on its own, which distorted the aspect for every
    layer); FrameInfo carries the factor (surface_scale) and the CSS size the
    host read (css_width, css_height), so that no layer has to read the
    canvas element or work the factor out again. THE RULE FOR ALL OF IT: additive - a field added to CanvasInput
    or FrameInfo is a MINOR version of the crate (NEW FIELDS COME WITHOUT A
    MAJOR VERSION in AGENT-README, whose list names them), its value for an
    application that does not use it changes nothing, and the code in this
    repository that builds or names every field (the Graphics crate's input
    tests, the test frontends, the sample) is updated in the same change.
  - THE CLOCK AND THE SHARED TIMELINE (src/clock.rs). With nothing
    registered the clock's arithmetic is exactly the frame-time clock's
    (a unit test compares it, bit for bit, with a copy of the old
    arithmetic over a scripted run; the existing clock tests are unchanged).
    NO PROVIDER IS CALLED WITH THE STATE BORROWED: a frame (drive_tick) is
    a few short accesses to the state with the provider calls between them
    - read the timeline (time_at_frame, rate, seek_count, state), work out
    the frame and the hand-over calls (frame_advance, which calls nothing),
    make the calls, then the cues: begin (what to cancel, what is due),
    and for each due cue prepare -> play or stop -> record; the methods
    likewise return the stops to make (SoundStops) and make them after
    letting go. A cue generation (bumped by every cancel) makes a sound
    asked for ahead during a change made from inside a provider call stop
    again at once. ClockState::tick_with (tests only) drives the same steps
    on a state the test holds, with stand-in providers. A FOLLOWING
    clock keeps an anchor (its time and the timeline's) and shows
    anchor + (timeline - anchor's timeline) x speed, held so that it never
    goes back; the anchor is taken again after a pause, resume, seek, speed
    change or jump. A JUMP is a change of the provider's seek_count between
    two frames (exactly; the size does not matter); for a provider whose
    count is 0 (it does not report moves) it is a timeline change that goes
    back, or forward beyond what the larger of the previous and the current
    rate allows, by more than TIMELINE_JUMP_TOLERANCE. A follower takes it
    as a seek (moves by it times its speed, delta 0, the cues restart). The
    frame in which the link changes (a provider registered, unregistered or
    replaced; following or controlling switched) advances on frame time, so
    the time never jumps; a frame whose timeline time is not finite does the
    same and does not count as linked (the link begins, or goes on, at the
    next frame with a time). THE CONTROLLER: a thread-local weak reference
    names the one controller (the newest wins; dropping it leaves the
    timeline alone); at the frame the link to a provider begins it hands
    over ONLY WHAT DIFFERS (hand_over: a clock with no frame and no seek of
    the application adopts the timeline's time; otherwise a seek only
    beyond HAND_OVER_TOLERANCE and not after its own forwarded seek; set_rate
    only for another rate; pause / resume only for another state), and
    seek_count and rate are read again after those calls so that its own
    hand-over seek is no jump. Then its time is the timeline's (held so that
    it never goes back, except at a seek or jump), except that the frame
    after its own seek shows exactly the sought time. The cues' map for the
    controller is clock time = timeline time.
  - SOUNDS AT POINTS (src/sound_cues.rs): each frame the clock hands the
    cues its step (time, restart, still, the map from clock time to timeline
    time, the lead); the cues start the sounds of the points reached since
    the last frame and of those within the lead (at their exact timeline
    time, kept as pending; the lead is at least SOUND_LEAD_FRAMES of the
    shorter of the last two frame intervals, capped by
    SOUND_LEAD_INTERVAL_LIMIT), apply the stop cues of the points reached
    (not to the sound a play cue of the same point started in the same
    reaching - counted by restarts),
    cancel the pending ones on a pause, seek, speed change or change of the
    points or cues, and remember a bounded number of started sounds. The
    rules a consumer reads are in AGENT-README (SOUNDS AT NAMED POINTS). THIS TIES THE CRATE TO ONE PLATFORM
    RELEASE: every platform republish that moves one of those crates means
    editing the crate's Cargo.toml to the new versions, building it against
    them (the materialize tests), and republishing with the new Core pin. Each
    dependency is on one line of its table (the gate reads it so).
  - ITS VERSION. cargo treats a name and version from a vendor folder as
    unchanging (it does not notice changed content under the same version),
    so change `version` in its Cargo.toml whenever its content changes in a
    package that ships; the archive folder's name follows. A change of the
    PUBLIC API is a minor version (or a major one if it breaks a caller);
    codebrix-webgpu-graphics names codebrix-webgpu's exact version, so bump
    both together. A NEW VERSION MOVES AN ENTRY OF EVERY FRONTEND'S LOCK: its
    Cargo.lock names the old version, which the materialized vendor folder no
    longer holds. The PLATFORM handles that (its AGENT-README is the
    authority on the rule): a lock that carries the platform's MARKER comment
    as its third line ("# CodeBrix.WebPlatform keeps this file in step ...")
    is brought in step by Materialize itself - exactly the moved entries,
    reported as "Cargo.lock brought in step (codebrix-webgpu-graphics <old>
    -> <new>)"; GraphicsDemo's two frontend locks carry the marker. A lock
    WITHOUT the marker is the developer's: Materialize leaves it alone and
    warns, and the build refuses with the exact `cargo update --offline -p
    <crate>` command to run. The consumer's side of this is a pitfall in
    AGENT-README.
  - GPU MEMORY IS GIVEN BACK (src/gpu_memory.rs). `wgpu`'s web backend does
    nothing when an object is dropped, and WebGPU frees the memory of a
    dropped object only when the browser's garbage collector finds it. So
    every texture, buffer and query set the three crates make is a GpuOwned
    (or, in the graphics crate, held by one: THE GRAPHICS CRATE, WHO HOLDS
    THE MEMORY): its last holder's drop puts it on ONE list of the page,
    which is worked off FREE_AFTER_MS later - never at once, because a frame
    recorded with it may not be submitted yet. After the destroy() calls each
    device gets an EMPTY SUBMISSION, and one more when its work is done: a
    browser gives destroyed memory back only when the device next does
    something (measured in Chrome: a destroyed texture on an idle device
    stays; with one empty submission it is gone within a third of a second).
    ANYTHING NEW THAT MAKES A TEXTURE, BUFFER OR QUERY SET WRAPS IT, and is
    kept beside its views and bind groups, which do not hold it. Outside a
    browser (a native program drawing with the crates) wgpu frees a resource
    with its last handle, and GpuOwned does nothing of its own.
  - A CANVAS THAT GOES (canvas.rs, let_canvas_go): its WebGPU context is
    unconfigured and the element made 1 x 1, so that its drawing buffers go
    although the element may be held for longer: Dioxus's interpreter
    (dioxus-interpreter-js, a third party's crate) keeps a removed node in
    its list of nodes until the node's number is used again. wgpu has no call
    for `unconfigure`; it is called by name through js_sys (no JavaScript of
    ours).
  - THE PAGE'S DEVICE WHEN THE PAGE IS HIDDEN (src/page_life.rs, and the
    boundary's option when_page_hides). OPT-IN: the default keeps the device
    and installs no listener at all. With a wish for the release, `pagehide`
    destroys the page's device (GpuContext::destroy marks the context lost at
    once; the browser's callback comes later), and `pageshow` with
    `persisted` raises every boundary's count, which unmounts its content and
    asks the page's one request again (its answer is stale: the context is
    lost). The pure half (PageLife) is tested on the host; the rest is proved
    in a browser (the sample's "Letting go" scene).
  - BEFORE THE BROWSER HAS ANSWERED (src/pending.rs, and the boundary's
    `pending`). OPT-IN: a boundary without `pending` shows nothing in that
    state. The state matters on a page that is drawn on the build machine:
    it is the only one that is the same for every visitor. The words of
    GpuPending are the owner's, to the letter (a unit test holds them);
    WebGpuPending has no property for the application's own sentence, on
    purpose - it goes beside the component.
  - A PAGE THAT ARRIVES ALREADY DRAWN (the platform's prerendered pages; its
    MAINTAINER-README has the mechanism). THE PAGE THE APPLICATION DRAWS
    BEFORE IT IS ATTACHED MUST BE THE PAGE THE BUILD MACHINE DREW, else the
    platform draws it afresh in place. So whatever the crate asks the browser
    waits for the platform's attach::attached() (the types crate), which is
    ready at once on every other page and in every other program, and never
    on the build machine; code that cannot wait answers "not known" while
    attach::attaching(). Where:
      asking.rs      may_ask, the one wait in front of both requests for an
                     adapter (request_page in boundary.rs and
                     GpuContext::request_with). It also waits for ever where
                     there is NOBODY TO ASK, which attached() does not know:
                     a component drawn by a native program that attaches
                     nothing, such as an application's unit test. For the
                     page's request that is every target but wasm32,
                     whatever native backends the program was built with
                     (with a context the boundary would make its children,
                     and a canvas needs a browser); for request_with only
                     where wgpu has no backend for the machine
                     (Instance::new would panic) - a program built with a
                     native backend gets its device from it.
      frame_loop.rs  delivers no frame while the application is being
                     attached, and starts nothing outside a browser (a
                     wasm-bindgen Closure and web_sys::window() panic there).
      page_life.rs   installs no listeners outside a browser. In one it may
                     do so at the first draw: they change nothing that is
                     drawn.
      canvas.rs, gpu_memory.rs, and the clocks of the Graphics and Animation
                     crates need nothing: they ask the browser only for a
                     canvas on the page or a device, and both come after the
                     answer to a request. Those two crates have no component
                     and ask the browser nothing else.
    ANYTHING NEW THAT A COMPONENT DOES WHILE IT IS FIRST DRAWN keeps the same
    rule and must run without a browser. The unit tests attach with
    test_page.rs's Attaching.
  - COMPONENTS ARE TESTED ON THE HOST with src/test_page.rs (compiled for the
    unit tests only): a page of a root component, its tasks run until nothing
    is left to do, and what it shows written as HTML. A device cannot be made
    there, so the boundary's choice of what to show is a function of its own
    (`area`), which the test of the children gives a stand-in for the context.
  - NO BACKEND CODE: nothing in it talks to the application's backend (no
    reqwest, no fetch); that is the platform's shared crate's job.
  - NO STYLESHEET: no CSS class names inside it; the application passes its
    classes in (class, heading_class, text_class).
  - It compiles for the host as well as for wasm32 (the surface creation has
    a host stub), so that its unit tests run on the host.
  - THE TRANSPARENT CANVAS (src/page_compose.rs, internal). The page
    composites a canvas as colour premultiplied in its sRGB values; the
    layers write linear premultiplied colour through the sRGB view, which
    stores sRGB(colour x alpha) - too bright wherever alpha is partial. So
    on a canvas with `transparent: true` the host gives the layers a texture
    of its own (target.format, the surface's size; CanvasFrame.texture and
    .view are that texture's) and, after the last layer, one full-canvas pass
    writes it onto the surface (in the surface's own, non-sRGB format):
    un-premultiplied, sRGB-encoded, premultiplied again. The layer contract
    does not change; opaque canvases are untouched. compose_pixel is the
    pass's arithmetic on the CPU, for the unit test. Every layer is handed the
    host's clear colour (CanvasFrame::clear_color; the struct is
    #[non_exhaustive] and made only by the host, so the field is additive):
    with target.alpha_mode it tells a layer whether its transparent parts
    reach the page through this compose (in sRGB-encoded values) or lie over
    an opaque colour (the Animation crate's coverage text reads it). Proved in a browser by
    the sample's two "on the page" scenes (a protocol screenshot of the page
    as composited: the page unchanged where nothing is drawn, a
    half-transparent square exactly the sRGB blend, no fringe at an edge).
  - Do not run cargo inside its folder; if you do, its target/ and
    Cargo.lock are git-ignored and never enter the archive. To check it by
    hand, copy it to a scratch folder with a .cargo/config.toml that points
    at a vendor folder holding the platform's crates and ours (a
    materialized frontend's) and patches codebrix-webplatform-types to a
    copy of the platform's types crate (a materialized frontend's
    platform/codebrix-webplatform/types):
        [patch.crates-io]
        codebrix-webplatform-types = { path = "<frontend>/platform/codebrix-webplatform/types" }


THE GRAPHICS CRATE
==================
Rust/codebrix-webgpu-graphics (in src/CodeBrix.WebPlatform.WebGpu.Graphics)
is the crate `codebrix-webgpu-graphics`, written here: the Rust counterpart of
the .NET library CodeBrix.WebGpu.Graphics (repository CodeBrix.WebGpu), built
on codebrix-webgpu. The consumer's view, with the porting rules and the C#
and Rust example side by side, is in AGENT-README.txt (THE
codebrix-webgpu-graphics CRATE). Everything THE FIRST-PARTY CRATE says above
holds for it too (not on crates.io; ours; exact dependencies; bump `version`
when its content changes; no backend code; host build for its unit tests; do
not run cargo in its folder). In addition:

  - DEPENDENCIES: codebrix-webgpu at its own exact version, wgpu, glam
    and bytemuck at the WebGpu crate set's exact versions, and gltf at the
    Graphics crate set's exact version, with the set's features (THE THIRD
    CRATE SET in VENDORED SNAPSHOTS). NEVER anything of the Animation
    package. No dioxus and no web-sys of its own: the canvas host is
    codebrix-webgpu's, and PNG and JPEG are decoded by codebrix-webgpu. The
    crate itself derives nothing (bytemuck's derive is not used); the one
    procedural macro in its build is gltf-derive, which gltf-json uses.
  - THE PARITY RULE (the owner's): the same FEATURES and the same SHAPE of
    API as the C# library - type names kept, members in snake_case, the same
    argument order, an options struct (with Default holding the C#
    defaults) where C# has two or more default arguments, a written-out
    Option<&str> where the only default is the label, Drop for Dispose,
    polled queues for events - for everything that makes sense in a browser.
    THE ONE DELIBERATE DIFFERENCE: a browser cannot wait, so device creation,
    readback and shader diagnostics are async, a validation error is queued
    (take_errors, C#'s TakeErrors), and the C# "throw with WebGPU's message"
    is an awaited form (validate, build_checked, try_create_shader).
    Existing licence-compatible Rust code is preferred over porting C# for
    what does the work INSIDE (nothing new is approved: propose a crate to
    the owner by name first).
  - A LAYER, NEVER ALONE: the crate draws into the frame the canvas host
    hands it (begin_canvas_frame), loads instead of clearing, and takes its
    time from the frame: NOTHING IT DRAWS READS A CLOCK. The one exception
    (the owner's) is measurement-only frame timing: FrameTimer reads the
    page's performance.now() (std::time::Instant on the host;
    src/queries/cpu_clock.rs) to measure CPU time for a read-out, and only
    when an application makes one; nothing drawn depends on it. No text of
    its own (text is the Animation crate's, as a layer).
  - THE ORDER OF ITS FEATURES (the owner's, agreed): 1 context, canvas
    frames, hosting, every built-in shader compiled in the browser; 2
    resources and the pipeline builder; 3 SpriteBatch; 4 the lit-mesh
    renderer, cameras and input; 5 the model-data API and static PBR models;
    6 sky, image-based lighting, skybox; 7 the HDR path and tone mapping; 8
    animation playback; 9 skinning and morph targets; 10 the rest. Each step
    ends visible in the GraphicsDemo "graphics" application, and the owner
    judges the look himself: no programmatic image comparison with the C#
    library, ever.
  - ONE DEVICE, ONE ERROR HANDLER (settled): WebGPU has one uncaptured-error
    handler and one device-lost callback per device. codebrix-webgpu installs
    both, ONCE per device (a thread-local registry of the page's devices,
    keyed by wgpu::Device, holding each device's hub weakly; every
    GpuContext constructor goes through it), and hands the errors to
    SUBSCRIPTIONS: every subscription sees every error that arrives while it
    exists; reading one never takes errors from another; each keeps at most
    a fixed number unread and counts the rest. GraphicsContext::take_errors
    is one subscription per context (clones share it); the Animation crate
    takes its own the same way. Neither crate, and no sample, calls
    on_uncaptured_error or set_device_lost_callback. The browser hands an
    error over when the device does work (a submission), which is why the
    sample's check submits empty work while it waits.
  - THE BATCHING RENDERERS (SpriteBatch, MeshRenderer) keep their CPU half
    in a type of its own (SpriteBuilder, MeshBatch), generic over the texture
    or geometry key, so that the batching is unit-tested on the host. Their
    begin takes the RenderPass and end takes it again (Rust's borrows); each
    starts its buffers over when RenderPass::frame_id changes. Buffers that
    grow are replaced at once: what is dropped is destroyed only a moment
    later (GPU MEMORY IS GIVEN BACK, above), so work already recorded in the
    frame stays valid.
  - WHO HOLDS THE MEMORY (src/internal/held_memory.rs). An application may
    drop a GpuTexture or a GpuBuffer that a bind group, material, render
    target or render bundle still uses (C# code does, and WebGPU allows it).
    So each of those keeps a claim (Hold) on the memory of what it was made
    with, found by the plain `wgpu` view or buffer in a registry of the
    page's (BindingEntry and RenderTargetView::new take plain `wgpu` objects,
    and stay as they are); the last claim frees. A `wgpu` OBJECT HANDED OUT by
    a public method (handle(), view(), color_view(), an environment's views)
    may be kept by the application, so that call LEAVES THE MEMORY TO THE
    BROWSER, as before: INSIDE THE CRATE USE raw(), raw_view() and the other
    raw_ methods, never the public ones, or the memory of what you touch is
    not freed. A cache of bind groups by texture makes them with
    create_cached_bind_group (no claims) and drops the entries whose view is
    no longer alive: whoever uses the group presents the texture. What only a
    renderer has and nobody else sees (its shadow maps) is a plain GpuOwned.
    A ModelRenderer lets a model go once no other handle of it exists.
  - THE BLEND PRESETS (src/pipelines/presets.rs) come in a straight form
    (AlphaBlend, Additive, Multiply) and a PREMULTIPLIED form
    (PremultipliedAlpha, PremultipliedAdditive, PremultipliedMultiply) for a
    source whose colour is already multiplied by its alpha - a render
    target's texels. Additive is `src * a + dst`, which takes a
    premultiplied texel down by alpha a second time; Multiply is
    `src * dst`, which turns the pixel under a transparent premultiplied
    texel black. The premultiplied presets are additive variants (the enum
    is not marked non-exhaustive: a caller's match without a wildcard arm
    would have to add them); their arithmetic is tested on the host against
    the straight presets (no GPU).
  - MODELS (src/models/): the model-data READER (ModelDataSet::read), the
    model types, Model (an Rc handle), ModelInstance and ModelRenderer - a
    port of the C# library's Model, ModelInstance, ModelRenderer and
    PbrModelRenderPath (same uniform and storage layouts, same packing of
    instances, node matrices, joint palettes and morph weights, same
    batching, mirroring and back-to-front blending). The C# GltfModelLoader's
    CPU half is src/gltf/ (below), its upload half
    GraphicsContext::create_models.
    ADDED (not in C#), in the same files and beside them: the finishing
    step in two halves (end_opaque, end_blended; end does both); the
    translucent sort key moved by the current morph weights and skin (the
    morph targets' centre shifts are worked out at load); the per-instance
    tint, alpha and emissive strength and node visibility (instances that
    use them are planned after the plain ones, so plain instances still
    batch as before); node world matrices by name; the model facts on Model
    and ModelData; material_mut and set_material_texture (only on the sole
    handle of a model); FRUSTUM CULLING with bounds grown at load
    (models/model_bounds.rs; the volume test in src/visibility/; the one
    rule in model_draw_plan::is_culled); two-pass drawing of blended
    double-sided parts; LOCAL LIGHTS and SHADOWS (src/lighting/
    local_lights.rs and shadows.rs: the CPU half; models/model_shadows.rs:
    the maps, the depth pipelines and the passes, on an encoder of the
    renderer's own, submitted at the pair's first finishing call; each pair
    of a frame its own set of maps); LEVEL OF DETAIL (models/
    lod_instance.rs: the types and the CPU choice; models/lod_dither.rs: the
    dither code and the host mirror of the shaders' dither arithmetic,
    whose WGSL copies in pbr_body.wgsl and shadow_depth.wgsl must stay
    identical text - a host test checks both); ModelRenderStats. The
    PbrFeatures SHADER features are the low contiguous bits and the
    pipeline-only flags sit above them (every_shader_variant maps the low
    bits straight to variants): a new shader feature goes at the low end
    and moves the pipeline-only flags up, with from_bits_truncate's mask and
    the tests that spell the masks. Prefer a shader of its own (as the water
    and effects have) to a new PBR feature: each one doubles the variants.
  - THE glTF LOADER (src/gltf/, not in C#): parsing through the gltf crate,
    and a BUILDER that is a port of the C# GltfModelBuilder (step for step
    the desktop library's loader: its normal and tangent generation, not
    MikkTSpace, and its warnings, word for word), producing the crate's
    ModelData / ModelDataSet, so that create_models and the renderer did not
    change. numerics.rs reproduces .NET's arithmetic where the result
    depends on it (normalising by division, the TRS matrix,
    Matrix4x4.Decompose, Matrix3x2.CreateRotation's snapping). Its own entry
    points, never inside load_model, so that an application that loads only
    blobs carries no glTF code. Images through codebrix-webgpu's decoders.
    Checked against THE REFERENCE CONVERTER on the test side (TESTING, THE
    glTF REFERENCE): keep the two in step when either changes. Differences
    from the C# converter, by decision: only PNG and JPEG are decoded; only
    the textures a material slot uses are decoded; vertex sharing
    (share_vertex_data; off gives the C# layout); nothing is repaired; an
    accessor that runs past its buffer view leaves its primitive out;
    max_texture_size averages pixels itself (alike, not equal to the C#
    resampler).
  - ANTI-ALIASING (src/presentation/: canvas_frame_target.rs,
    multisampling.rs, the sample count in HeadlessRenderTarget and
    RenderTargetView): 1 or 4 samples per target; every renderer keys its
    pipelines by TargetFormats (colour, depth, sample count);
    RenderPass::set_pipeline checks a pipeline against its target. A
    4-sample canvas layer resolves into a texture of its own and lays it
    over the canvas when its GraphicsFrame is dropped (WebGPU's resolve
    would replace the layers below). A multisampled DEPTH texture has
    TEXTURE_BINDING usage (the water's capture reads it; probed in Chrome).
    Shadow maps stay at 1 sample (a comparison sampler cannot read a
    multisampled texture).
  - THE EFFECTS (src/effects/: glow layer, bloom, particles;
    src/queries/frame_timer.rs) and WATER (src/water/: the wave field, its
    CPU twin WaveCore shared by WaveField and the public CpuWaveField,
    open-water waves, the water surface, its scene capture) are new files
    with OUR OWN shaders (glow, bloom, particles, wave_field,
    water_surface, water_capture .wgsl - the surface's sun map declared by
    water_sun_map.wgsl or, for cascades, water_sun_cascades.wgsl, joined to
    it by concat! -, listed by EffectShaders::all() and
    WaterShaders::all(), not by BuiltInShaderSource::all): THE WGSL COPY
    rules below do not apply to them. Each shader has a host-tested twin in
    Rust that must stay in step with it: particles.wgsl with
    effects/particle_math.rs, glow.wgsl with effects/glow_drawing.rs,
    wave_field.wgsl with water/wave_math.rs,
    water_surface.wgsl with water/water_math.rs and water/gerstner_math.rs
    (the uniform record's offsets are asserted against the WGSL struct's
    field order). The wave field damps the VELOCITY, not the height (a
    damped height acts as a spring that reflects waves at an absorbing
    edge); it follows the canvas clock's DELTA, at a fixed step rate. Prove
    every new or changed shader in Chrome, not only in naga: Chrome refuses
    a texture sample or a derivative inside a branch, and a float literal at
    f32's limit, that naga accepts.
    The frame bind group binds the chosen environment's irradiance and
    prefiltered cubes and the context's BRDF LUT (AmbientLighting::
    Environment, C#'s SelectEnvironment: the lighting's environment or the
    context's default sky), or 1 x 1 placeholders for the hemisphere; the
    renderer keeps the groups of the last few environments.
    THE FORMAT is the Graphics package's: the .NET writer
    (src/CodeBrix.WebPlatform.WebGpu.Graphics/Models, ModelDataWriter and its
    Internal/ encoder) and this reader must change TOGETHER. A change that
    an older reader can skip (a new section, longer records) raises the
    MINOR version; anything else raises the MAJOR version, which an older
    reader refuses with a message. Keep the record layouts documented in
    the writer's code and in the reader's offsets in step, regenerate the
    fixtures (TESTING), and bump the crate's version.
  - ANIMATION (src/animation/, and ModelInstance's player and pose edit): a
    port of the C# library's Animation/ (AnimationPlayer, AnimationState,
    the internal AnimationSampling; AnimationLoopMode) and of
    ModelInstance.Animation / BeginPoseEdit / ModelPoseEdit - the same
    sampling, the same per-layer blending with its scratch accumulators, the
    same fade and loop arithmetic, the same rest-pose return on stop.
    Differences, all forced by Rust's ownership or by the browser: the
    playback state (PlayerData) lives in the instance and
    ModelInstance::animation() hands out an AnimationPlayer that BORROWS the
    instance (C# hands out an object that refers back to it); the player's
    core works on slices of the model's nodes and clips and of the
    instance's pose (PoseSource, PoseTarget), so it is unit-tested on the
    host without a Model (which needs a device); a state cannot remove
    itself, so AnimationState::stop and a fade to 0 over no time with
    stop_when_zero MARK it and the player removes it at its next call; C#'s
    ClipFinished callback is finished_clips() after an update; overloads by
    name are the `_named` twins; C#'s throws are Err(GraphicsException);
    the pose edit is a guard that ends on drop (Rust's borrow forbids
    reading, drawing or animating during it, which C# checks at run time).
    ADDED (no C# counterpart): update_to(time) / update_all_to, which take
    the frame's TIME and advance by the difference to the previous one, so
    the host's clock - pause, speed and seeks - drives playback (THE
    LAYERING RULE: a player never reads a clock). Skinning and morph targets
    need nothing here: the model renderer reads the instance's joint
    palettes and morph weights (its data path is the C# PbrModelRenderPath's).
  - LIGHTING (src/lighting/, src/images/, src/presentation/): a port of the
    C# library's Lighting/ (EnvironmentMap, EnvironmentOptions,
    ProceduralSkyOptions, FloatImage, RadianceHdrDecoder, SkyboxRenderer,
    ToneMapper, the internal EnvironmentBaker, GraphicsContext.Environments),
    of its GPU MipmapGenerator and GenerateMipmaps, and of
    HeadlessRenderTarget - same uniform layouts (BakeUniforms 80 bytes in
    256-byte slots, SkyUniforms 112, SkyboxUniforms 96, ToneMapUniforms 32 -
    48 here: the viewport row of apply_in_pass is ours),
    same passes in the same order, same option clamping. Differences: no
    Parallel.For (the CPU halving of over-wide panoramas and the half-float
    conversion run on one thread; the half conversion is our own small
    round-to-nearest-even function, no crate); for environments no image
    decoding but the .hdr decoder (CreateEnvironment(path/stream/Image) become
    create_environment(&FloatImage) and create_environment_from_bytes(.hdr);
    textures from PNG and JPEG files go through codebrix-webgpu's decoders,
    create_texture_from_png / _jpeg / _image in src/context/);
    EnvironmentMap is an Rc handle holding only wgpu objects, and the
    context's EnvironmentCache (baker pipelines, LUT, default environment)
    and MipmapGenerator hold no context, so nothing forms a reference cycle;
    the skybox, tone mapper and model renderer key their bind-group caches
    by environment id / texture and keep the last few (C# drops disposed
    ones). The CPU parts (option resolution, sky packing, half conversion,
    halving, the decoder, ToneMapper::map) are unit-tested on the host, the
    decoder and the curves with the C# library's own test values.
  - THE REST (src/images/animated_texture.rs, src/bundles/,
    src/frames/{compute_pass, graphics_frame_commands, indirect_args}.rs,
    src/pipelines/compute_pipeline_builder.rs, src/queries/,
    src/resources/{gpu_buffer_mapping, gpu_texture_readback,
    texture_region}.rs): ports of the C# library's AnimatedTexture (C#'s
    frame arithmetic on 100-nanosecond ticks, its storage choice, its
    premultiply rounding; frames as RGBA8 slices, times as seconds), the
    Bundles/ (RenderBundleBuilder RECORDS the calls and replays them into
    wgpu's bundle encoder at finish, as C# replays them into a rehearsal;
    finish_checked awaits WebGPU's verdict where C# throws), the indirect
    argument records and their checks, ComputePipelineBuilder and
    ComputePass, the queries (GpuQuerySet, PassTimestamps, GpuTimer),
    buffer mapping, TextureRegion and TextureCopyLayout, the frame's
    copies, clears and resolves, the async texture and target reads, and
    the Wrap* factories. Differences: every read that waits in C# is async;
    GpuTimer is an Rc handle so a spawned task can read while the layer
    resolves, and it skips the copy into its read-back buffer while a read
    maps it (WebGPU refuses that copy); a bundle on a depth format without
    stencil is made stencil-read-only (the browser's passes are, and a
    bundle must agree); SpriteBatch keys its texture bind groups by the VIEW
    (an animated texture's frames are layer views of one texture);
    GraphicsContextOptions gained optional_features (no C# counterpart: a
    feature asked for only where the adapter has it - how a page detects
    timestamp-query without requiring it) and request_all_adapter_features
    (C#'s RequestAllAdapterFeatures). REFUSED, with a message:
    OCCLUSION query sets - wgpu 30.0.2's WebGPU backend
    (src/backend/webgpu.rs, begin_render_pass) never sets the descriptor's
    occlusionQuerySet, so the browser rejects BeginOcclusionQuery and the
    whole frame's command buffer is invalid (seen in Chrome); re-check on
    every wgpu upgrade (vendoring/wgpu/UPGRADE-README.txt) and lift the
    refusal in check_query_set when the backend passes the set. Not ported,
    because a browser has none: encoder and in-pass timestamps,
    pipeline-statistics queries, ClearTexture, MultiDraw*IndirectCount,
    immediates (wgpu's browser backend panics on most of these, so the
    crate never calls them). The CPU parts are unit-tested on the host (the
    animated texture's frame index, durations, storage choice and
    premultiply; region checks and row packing; indirect and clear checks;
    query-set checks; the timer's millisecond arithmetic; the options'
    feature choice); the GPU parts are proved by the sample's "More" scene.
    THE C#-TO-RUST PARITY AUDIT of the public surface (type by type, with
    what is not in the browser and why) is the basis of AGENT-README's list
    WHAT A DEVELOPER PORTING C# CODE WILL NOT FIND: keep that list in step
    when either library changes.
  - THE ORBIT CONTROLLER is the one type with no C# counterpart: the C#
    library leaves input to each viewer (the desktop and Android hosts of
    WebGpuModelViewer). Its numbers are theirs (drag 0.008 / 0.006 per pixel,
    wheel 0.9 / 1.1, auto-orbit 0.7 + 0.18 t, the Android limits pitch
    0.05..1.35 and distance 3..30). THE DRAG CONVENTION (the owner's): the
    content follows the pointer - a rightward drag lowers the yaw, so the
    scene swings right under the pointer; a PAN moves the target so that the
    content at the target's depth follows the pointer exactly (set_viewport
    gives it the camera and the canvas height). Also not in C#: with_limits,
    panning (pan_enabled, pan_bounds), frame_box, and the orthographic zoom
    (apply sets orthographic_height in proportion to the distance; the
    ratio lives in a Cell because apply takes &self, so the controller is
    not Sync). Camera::world_to_canvas / canvas_to_ray / fit_distance /
    fit_orthographic_height and Ray (drawing3d/ray.rs) are the picking and
    framing helpers.

THE WGSL COPY. The crate's shaders (src/shaders/wgsl/) are a ONE-WAY copy of
the WGSL string constants of the C# library: Shaders/BuiltInShaders.cs (Sprite,
LitMesh), Shaders/PbrShader.cs (Body), Lighting/EnvironmentShaders.cs (Common,
Equirect, ProceduralSky, Irradiance, Prefilter, BrdfLut, Skybox, ToneMap) and
Images/MipmapGenerator.cs (Wgsl), one .wgsl file each, compiled in with
include_str!. No "copied from" header and no attribution (the owner's rule for
his own code; that repository says its WGSL is its own). How the copy is
made, so that the next one is the same:
  - each file is the text of the C# verbatim string exactly, WITHOUT the
    newline that opens the string (the line after @"), up to the closing ";
  - the bakers that C# writes as `Common + @"..."` are
    concat!(environment_common.wgsl, "\n", <its file>) in Rust: the same text
    as C#'s but for that first newline;
  - PbrShader::source(features) writes, as C#'s Source(PbrFeatures), one
    `const NAME: bool = true|false;` line per shader feature in C#'s order,
    then a newline and the body: C#'s output for C#'s features.
OUR ADDITIONS TO THE COPY. pbr_body.wgsl carries additions of this
repository that the C# library does not have - the local lights, the
shadows, the level-of-detail dither, the per-instance tint, alpha and
emissive strength, emissive times vertex colour - each marked "Not in C#"
in the file, and PbrFeatures has shader features of ours after C#'s
(LOCAL_LIGHTS, SHADOWS, DITHER_FADE), so the PBR source is C#'s plus them.
shadow_depth.wgsl is ours entirely. A re-sync keeps every addition.
CHANGES FORCED BY THE BROWSER: NONE. Every built-in shader, and every one of
the PBR shader's feature combinations, compiled in Chrome (on the laptop's
Intel adapter, through Vulkan) with no error and no warning, unchanged. When a
browser's compiler ever refuses one, fix OUR copy with the smallest change,
record it HERE (file, line, the browser's message, the change), and tell the
owner (the C# copy is not edited from this repository).
TO RE-SYNC after the C# library's WGSL changes: repeat the copy above, keep
every change recorded here, run the crate's unit tests and the GraphicsDemo
"Shaders" scene in the browsers that matter, and bump the crate's version.
THE TONE-MAPPING CURVES in tone_map.wgsl (and again in Rust, ToneMapper::map)
follow three outside sources (aces_fitted: BakingLab's ACES.hlsl, MIT;
aces_narkowicz: Narkowicz's post, CC0 elected; pbr_neutral:
KhronosGroup/ToneMapping, Apache-2.0), and the RADIANCE .hdr DECODER follows
the logic of stb_image.h's HDR loader (nothings/stb, MIT or public domain at
the user's choice; public domain elected). All four are listed, with the MIT
text of BakingLab, in the hand-written header of the Graphics package's
notices (the gate requires the four entries); keep it in step if the curves
or the decoder change.


THE ANIMATION CRATE
===================
Rust/codebrix-webgpu-animation (in src/CodeBrix.WebPlatform.WebGpu.Animation)
is the crate `codebrix-webgpu-animation`, written here: real-time 2D animation
with the names and concepts of the .NET library CodeBrix.Imaging.Drawing.NoSkia
(repository CodeBrix.Imaging.Drawing), drawn by the crate's OWN renderer as a
layer of the codebrix-webgpu canvas host. The consumer's view, with the
porting rule and the C# and Rust example side by side, is in AGENT-README.txt
(THE codebrix-webgpu-animation CRATE). Everything THE FIRST-PARTY CRATE says
above holds for it too (not on crates.io; ours; exact dependencies; bump
`version` when its content changes; no backend code; host build for its unit
tests; do not run cargo in its folder). In addition:

  - DEPENDENCIES: codebrix-webgpu at its own exact version (and through it
    wgpu, glam, dioxus, web-sys, and the PNG and JPEG decoders behind
    ImageSource::from_png and from_jpeg - decode_png / decode_jpeg; png and
    zune-jpeg are the WebGpu package's crates, not this crate's), harfrust
    at the WebGpu crate set's exact version (the WebGpu package's crate,
    which its text facility uses too), kurbo, peniko, i_overlay, usvg,
    svgtypes and velato at the Animation crate set's exact versions (THE
    SECOND CRATE SET above), and serde_json
    at the platform's (velato's JSON reader, which the Lottie module also
    uses). The `color` crate (the Oklab / Oklch mixing of painting/) is
    reached through peniko's re-export (peniko::color), not named. NEVER
    anything of the Graphics package: a 3D scene or a wave field reaches the
    crate as a plain wgpu::TextureView. No dioxus and no web-sys of its own
    (the one browser call, performance.now() in rendering/cpu_clock.rs, goes
    through codebrix_webgpu::wgpu::web_sys::js_sys by reflection).
  - NEW FIELDS AND THE VERSION (the owner's decision): a public struct that
    gains fields, or an enum that gains a variant (DrawingNoiseKind::Caustics),
    is released as a MINOR version, not a major one. AGENT-README tells
    consumers to write struct literals with `..Default::default()` and lists
    the types that gained fields (NEW FIELDS COME WITHOUT A MAJOR VERSION):
    keep that list current, and give every new field a Default that draws
    exactly what was drawn before.
  - THE PARITY RULE (the owner's, as for Graphics): C# type names kept,
    members in snake_case, the same argument order, option structs with
    Default for C# default arguments, Result or Option with a message that
    says what to do where C# throws, named constructors for overloads, Drop
    for Dispose. Existing licence-compatible Rust code is preferred over
    porting C# for what does the work inside (kurbo flattens and strokes;
    vello's code is taken where it fits).
  - THE RULE OF THE CRATE: nothing it DRAWS depends on a clock. Every time
    comes from the frame (the host's one clock: pause, speed, seeks, named
    points), and every value drawn is a function of the time and of what is
    passed in (seeds included: no randomness from anywhere else), so a seek
    shows exactly what playing shows - the ripple field, the rain, the boil,
    the sketch helper, the painting timeline and the checkpoint cache all
    keep it. THE ONE EXCEPTION (the owner's amendment): measurement-only
    frame timing - RenderStats' record_ms / build_ms / encode_ms, read
    through the internal rendering/cpu_clock.rs (performance.now() in a
    browser, std::time::Instant on the host). Nothing drawn may ever read
    it. The one place the rule cannot hold is an application's texture fed
    by a simulation or a video (WaterSource::Texture, a texture colour
    source): the rustdoc says plainly that such a scene cannot be rewound.
  - HOW A FEATURE IS PROVED: every feature ends visible in a scene of the
    GraphicsDemo "animation" application, and the owner judges the look
    himself: no programmatic image comparison with the C# library, ever.
    A default he chooses by eye is stated plainly in the rustdoc and in
    AGENT-README ("default 2.0"); a change of it changes both. The crate
    ships NO artwork and NO brush styles; demo pictures and tips are made in
    code in the sample.
  - EVERY SHADER CHANGE IS PROVED IN A BROWSER, NOT ONLY VALIDATED. The WGSL
    validator used on the host (naga, in a scratch checker outside the
    repository - it is not a dependency) ACCEPTS two things Chrome's WGSL
    compiler REJECTS, both found this way: a texture sample with implicit
    derivatives (textureSample) inside a branch - keep every such sample and
    derivative outside branches and pick coordinates with select(); and a
    float literal at the limit of f32 (3.4028235e38) - use a large ordinary
    value (1.0e9) instead. So a WGSL change is done only when a page that
    uses it has run in Chrome with no WebGPU validation error (subscribe to
    the device's errors and read them every frame).
    The areas with notes of their own: PIXEL PLANES, THE GPU HALVES AND THE
    PAINTERLY PLAYBACK; the SVG DOCUMENTS bullet below; LOTTIE IN THE
    ANIMATION CRATE.
  - LAYOUT: src/lib.rs (the crate's documentation and exports),
    src/color.rs and src/geometry.rs (Color as straight sRGB bytes, PointF,
    RectangleF), src/animation/ (Easing, EasingKind, StepPosition,
    CubicBezierEasing, ColorRamp, AnimationTimeline, TimelineCue,
    PlaybackController, and their tests), src/fills/, src/paths/ (with
    stroke_width_mode.rs - fixed-width strokes, tests_fixed_width.rs - and
    path_sketch.rs - the sketch helper, tests_sketch.rs),
    src/shapes/ (TextShape and TextBlockShape among them, and
    brush_strokes_shape.rs: BrushStrokesShape), src/text/
    (FontRegistry, FontVariation and FontVariationAxis, TextAlign,
    MissingCharacterMode, MissingCharacter, TextRendering and
    CoverageBackground (text_rendering.rs), ShapedCluster, the layout engine TextLayoutEngine and its results;
    INTERNAL: the font face with its caches, the shaping step, and the text
    and layout tests), src/captions/ (CaptionTrack and its SRT / WebVTT
    parser, CaptionStyle, CaptionPresenter, CaptionPlacement, PlacedCaption),
    src/formations/, src/planes/ (DrawingPlane, DrawingPlaneImage, the
    filters, blends, transitions, DrawingRandom, DrawingNoise - with
    drawing_caustics.rs, the caustics kind, the CPU mirror of noise.wgsl's
    caustics_once -, particles and motion blur), src/painting/ (the
    painterly playback, and the painting's planning and colour:
    direction_field.rs, direction_guide.rs, detail.rs, stroke_layout.rs,
    painting_timeline.rs, color_mix.rs, color_rules.rs - with the CPU
    mirrors of the stroke shader's colour arithmetic -, tests_fields.rs,
    tests_timeline.rs, tests_color.rs), src/strokes/ (the stroke sets: the
    records and sets, BrushTips, StrokeAnchor, StrokeBoil and boil_epoch,
    StrokeFlow, the colour sources of stroke_color.rs, StrokeCheckpoints and
    the cache's CPU half, BrushStrokeMorph; INTERNAL: stroke_gpu.rs and
    stroke_color_gpu.rs - the 64-byte record and the draw block, their
    layouts in the header comments, CPU mirrors of the shader -; tests.rs,
    tests_gpu.rs, tests_color_gpu.rs, tests_checkpoints.rs, tests_morph.rs),
    src/water/ (RippleField, RippleDrop, RippleOptions, RippleRain,
    RippleSwell, SwellWave, WaterSource, WaterRefraction, WaterGlints,
    CausticLight, WaterReflection; INTERNAL: ripple_math.rs - the GPU records
    and the per-point evaluation in f32, the reference the composite
    shader's ripple loop transcribes -; tests.rs, tests_water_gpu.rs),
    src/images/ (ImageSource, SpriteSheet, from_png and from_jpeg -
    image_source_png.rs and image_source_jpeg.rs, thin calls to
    codebrix-webgpu's decode_png / decode_jpeg - the picture-pixels form,
    and live_picture.rs - LivePicture and its upload bookkeeping),
    src/effects/ (DrawingMask, DrawingEffects, DrawingFrameOperations, and
    surface_finish.rs: SurfaceFinish, CanvasWeave, the finish's pass data
    and CPU mirrors of the weave and the shading),
    src/svg/ and src/lottie/ (below), src/mask_meaning.rs, src/safe_areas/,
    src/models/ (DrawingLayer, ElementId, DrawingTransform, DrawingCamera,
    AnimatedProperty, BindingTarget, BoundTrack, AnimationBinding,
    DrawingAnimations and its editor DrawingAnimationsMut - its path,
    train and formation bindings in drawing_animations_motion.rs, its text bindings in
    drawing_animations_text.rs, the combining order in binding_combine.rs -
    PathTravelOptions, PathTrain, StaggerOrder / StaggerOptions /
    StaggerTracks, and the model tests), src/layout/ (DrawingLayout, LayoutAnchor,
    LayoutPosition, LayoutReference), src/drawing_session*.rs (with
    SessionRenderOptions, the painting exports and the layer transitions;
    drawing_session_blend.rs - SessionBlendMode -, drawing_session_paint.rs -
    SessionPaint, LinePaint -, drawing_session_wipe.rs - SessionWipe,
    WipeEdge -, and their tests drawing_session_looks_tests.rs),
    and src/rendering/ (CanvasCalibration;
    VectorScene, the low-level door the session records into, and
    vector_scene_text.rs - its text door and the coverage-text runs; AnimationLayer
    with its control handle and RenderStats; offscreen_renderer.rs -
    OffscreenRenderer, the renderer without a canvas: core/mod.rs's
    FrameOutput is what a draw needs of a frame, given by a canvas frame or by
    the application's texture; picture_target.rs -
    PictureTarget, the canvas frame number every AnimationLayer publishes and
    the late-read rule; DebugOverlay; INTERNAL: scene_look.rs - where the
    looks are applied as the session records -, cpu_clock.rs - the one
    measuring clock) with the INTERNAL renderer core in src/rendering/core/
    (texture_ledger.rs among it: what is uploaded and the residency sweep;
    gpu_timer.rs: the opt-in pass timestamps behind RenderStats::gpu_ms;
    target_window.rs: the content-sized targets' window and rule).

TEXT BLOCKS, PATH QUERIES, COMBINED BINDINGS, FORMATIONS AND SAFE AREAS HAVE
TWO HALVES: their CALCULATION (the layout engine, reveals, staggers, captions,
text along a path; path queries, combined bindings, rolling and trains,
formations, safe areas) is checked value for value against NoSkia's own
output, and its drawing half sits beside it (the TextBlock shape kind and
its encoding, the session's layout_text / draw_text_block / draw_captions,
the reveal and stagger bindings, the text train, the safe-area overlay's
drawing) with path combining.
Keep the calculation as it is unless NoSkia changes; its tests pin NoSkia's
numbers.
  - TEXT BLOCKS (shapes/text_block_shape.rs): a filled block draws each glyph
    from the renderer's geometry cache under the same key as TextShape's
    glyphs; a partly revealed cluster draws with its alpha multiplied (no
    offscreen layer); an outlined or merged block draws its clusters' outlines
    as paths (OUTSIDE placement: the stroke in a layer of its own, the glyphs
    cut out destination-out, then the fill). merge_overlaps keeps each
    cluster's simplified outline in a cache shared by clones and pieces,
    made when merging is switched on, never while drawing.
  - CAPTIONS: draw_captions is an AnimatedShape rebuilt from the presenter's
    placed captions at each time (the presenter caches its layouts and
    placements). Against the frame by default; the safe-area guide is the
    opt-in CaptionPlacement::from_guide (the owner's rule).
  - THE SAFE-AREA OVERLAY is drawn by DrawingSession::render_with after the
    layers and before the debug overlay, in the pixels of the aspect-fitted
    frame, each part (mask, ring) in one group at its alpha so overlaps never
    darken; MSAA edges (C# draws it without anti-aliasing).
  - PATH COMBINING (paths/path_clipper.rs, internal; the public calls in
    paths/path_geometry_combine.rs): NoSkia's PathClipper - its flattening in
    double precision (path_area_query.rs flatten_f64), its 1/1024 grid and
    range check, its Region / Combine / CombineAll rules and its STROKER (the
    owner's decision: NoSkia's own joins, not i_overlay's stroke or offset) -
    with i_overlay's integer overlay (i64) where NoSkia calls its polygon
    engine. i_overlay takes one fill rule for both operands, so operands of
    different fill rules are reduced to their regions first (the same area).
    Dashes are cut by kurbo's dash iterator before stroking (C# has its own
    Dash). The polygons cover NoSkia's areas; their start vertices and order
    are i_overlay's.
  - SVG DOCUMENTS (src/svg). Two halves, each its own files:
    THE CALCULATION (drawing_svg.rs, scene_builder.rs, scene_walker.rs,
    animation/): the document's text is prepared (ids for animated elements
    without one, `isolation:isolate` on animated shapes so that usvg gives
    them a group of their own - dropped again in the scene - and ids for the
    elements inside an animated element that set an inherited property
    themselves), read by usvg into a tree (fonts from the application's
    bytes; an href resolver of our own that never reads a file), turned into
    the crate's scene of parts, and walked per time with the document's own
    SMIL / CSS animation frame and the program's part overrides into a flat
    draw list. INHERITED PROPERTIES (fill, stroke, their opacities, stroke
    width, dashes, visibility) animated on a group stop at an element that
    sets the property itself (SvgScene::own_style, Inherited::stop in the
    walker) - what browsers do. Display hides a subtree; visibility is
    inherited and can be set back by a descendant. Animations whose target
    id usvg cleared (inside <use>d content) are named in the report
    (AnimationTargetInsideUse). THE DRAWING (svg_encode.rs,
    drawing_svg_session.rs): ShapeKind::Svg holds a DrawingSvgShape; its
    encode takes the draw list of the session's time (bindings applied to a
    copy of the parts) and maps each command onto the VectorScene: groups to
    push_layer (blend modes; the renderer keeps a group offscreen when a blend
    or a mask inside it needs that), the one plain blur to push_effects
    (radius = 2 x stdDeviation), a one-shape clip to a stencil clip, a
    several-shape clip to a group whose content is then kept destination-in
    by the shapes drawn together (their UNION; nesting one clip per shape
    would be their intersection), masks to a destination-in group clipped to
    the mask's region, fills and strokes with solid and gradient brushes
    (two-point radial for the focal point), images through fill_picture when
    the application supplied pixels. Text is usvg's: laid out by usvg and
    drawn as the paths of its flattened glyph outlines (the crate's own text
    engine is not used for SVG text, so SVG's layout rules - anchors, tspans,
    textPath, spacing - are usvg's). THE DOCUMENT'S BOX (not in C#, additive:
    nothing changes for a shape that sets neither field): DrawingSvg records
    at load whether the root declares its size, by usvg's own sizing rule (a
    viewBox, or a width and a height that are not percentages; otherwise usvg
    takes the box from the drawing, from (0, 0) to its bottom-right corner);
    svg_drawn_bounds.rs measures what a draw list draws (stroke outlines
    through kurbo's stroker, clips and mask regions by their boxes, a blur's
    three-sigma reach, mask content left out), kept once per document in a
    OnceLock; natural_source() is the .NET GameEngine's SvgResource rule for
    size-less documents (the drawn bounds joined with the origin);
    DrawingSvgShape::source is the document rectangle fitted into the
    destination (content_transform = fit(source) x translate(-source's
    corner); with None the old arithmetic, untouched) and clip_to_document
    pushes the fitted box as a clip for Meet, Stretch and None (default off:
    a browser would clip, but an existing application's drawing must not
    change). Host tests: svg/tests_scene.rs, tests_smil.rs, tests_css.rs,
    tests_draw.rs (the draw tests' text test reads the test project's
    Roboto), tests_bounds.rs (the size rule, the drawn bounds, the four
    documents of the .NET SvgResourceTests, sources in every fit mode, the
    clip, a session drawing it).

TEXT, IN A PAGE. src/text and src/shapes/text_shape.rs.
  - FONTS FROM BYTES ONLY. FontRegistry::register_font takes the bytes of a
    font file (from the backend through the generated `_bytes` call, or
    packed into the frontend); there is no path or stream overload, no
    system font and no fallback font. The registry is a shared handle
    (Rc), so a session, its shapes and an overlay see a font registered
    later. Family names come from the font's name table (or an override);
    None means the first registered font; the errors are C#'s messages.
  - THE FACE (text/font_face.rs, internal): the read-fonts model harfrust
    re-exports (harfrust::font), which owns the bytes; the metrics the text
    needs; and two caches that live as long as the face - glyph outlines in
    FONT UNITS (y up, drawn once per glyph by the font reader, unhinted) and
    shape plans per direction, script and kerning switch. Each face has a
    program-wide number, the renderer's key for its glyphs.
  - SHAPING (text/text_shaping.rs, internal): ONE run per line, in the
    direction and script harfrust guesses from the first strong character
    (no bidi; mixed directions are not reordered). Kerning off = the `kern`
    feature off. Glyphs are grouped into clusters by harfrust's cluster value
    (a UTF-8 byte offset) - not NoSkia's heuristic of matching glyphs back to
    characters. Tracking is added per cluster, as NoSkia's TextOutline does.
  - MISSING CHARACTERS (the owner's rule; NoSkia has none of it): glyph 0
    marks a cluster as missing; its advance is the .notdef glyph's own, else
    the space's, else half an em; the characters the character map lacks
    (default-ignorable ones never count) are reported in text order.
    MissingCharacterMode: ShowTofu (default) draws glyph 0 when it has ink,
    otherwise the face's hollow box (two opposite contours inside the
    advance, baseline to cap height, kept in the outline cache under a
    reserved key); FontDefault draws glyph 0 as it is; Blank draws nothing.
  - DRAWING: a TextShape keeps (outline key, position) pairs; each glyph is
    recorded with VectorScene::fill_cached under a key made from the face's
    number and the glyph, with the transform that places and scales it (y
    flipped). So the renderer's geometry cache holds each glyph's flattened
    fan once per scale step and the batching joins glyphs that do not
    overlap; text costs no flattening from frame to frame. A gradient fill is
    in calibrated units: each glyph's brush transform places it back.
  - THE DEBUG OVERLAY (rendering/debug_overlay.rs): C#'s lines and plate
    geometry, in output pixels, drawn last by DrawingSession::render_with;
    it fails soft without a usable font.
  - FADES: DrawingSession::render_with draws the background fill OUTSIDE
    the session's opacity group (C#'s rule: the background is not faded),
    can leave the background out, and can draw into a part of the canvas
    (clipped to it), which is how one session is placed in another's frame.

THE ANIMATION MODEL AND PATHS, IN A PAGE. src/animation (KeyframeTrack and
Keyframe, TrackValue, TrackLoopMode), src/models, src/layout, src/paths.
  - IDS FOR REFERENCES. C# binds the element OBJECT; Rust shapes are values
    owned by their layer, so every DrawingShape carries an ElementId (a
    program-wide counter; a clone keeps it). A binding names its target by
    id, layer name or "the camera"; DrawingSession::set_time applies the
    bindings by finding each target (layers, then groups, depth first) -
    fine for the hundreds of elements a scene has.
  - THE BINDING EDITOR. session.animations_mut() returns
    DrawingAnimationsMut, which borrows the session, so a binding is checked
    against the element, layer or camera when it is made (C# checks the
    object it is handed). Replace, Add and Multiply bindings exist (C#'s
    BindingMode; the combining order is in binding_combine.rs); a property
    the target does not have is refused with a message. Callbacks (bind_callback) cannot reach the session.
  - set_time = C#'s Time setter: bindings in order, then every AnimatedShape
    rebuilt (layers and groups), then time windows apply when drawing.
  - THE BACKGROUND DEFAULT. DrawingSession::render draws NO background
    (SessionRenderOptions::default() has include_background false) - the
    owner's "on the page" rule; C# draws it by default. The demo's scenes
    call render_with_background.
  - DRAWING: an element's transform is multiplied in when it is encoded; a
    layer's matrix is calibration x camera(parallax) x layer transform (C#'s
    order). A group or animated shape below full opacity is pushed as one
    layer (the renderer folds a one-draw group into its paint).
  - PATHS. paths/path_measure.rs (internal) splits a kurbo BezPath into
    contours of segments with kurbo arc lengths (accuracy 1e-4) and gives the
    point and tangent at a distance and the segments between two distances;
    PathGeometry's get_point_at and trim, PathMorph's sampling and
    bind_along_path stand on it. The builder's rectangle, rounded rectangle
    and ellipse are written as C#'s PathGeometryBuilder writes them (start
    point, direction, the kappa cubics), so trims and morphs start where
    NoSkia's do. PathMorph is a line-by-line port of C#'s (pairing, sampling,
    shoelace direction, best shift). A PathShape with a morph keeps the
    in-between of its fraction as its geometry; the trim is applied when it
    is drawn.

THE RENDERER, IN A PAGE. src/rendering/core: build.rs (the CPU half),
paint.rs (paints, gradient ramps, the radial set-up), gpu.rs (pipelines,
targets, encoding, the testing readback), texture_ledger.rs (what the GPU half
uploads and keeps), and the WGSL modules gpu.rs assembles from pieces:
common.wgsl + noise.wgsl + paint.wgsl (the stencil and cover module),
common.wgsl + noise.wgsl + strokes.wgsl (the stroke sets), common.wgsl +
composite.wgsl (the compositing module), common.wgsl + glyphs.wgsl (coverage
text) and effects.wgsl (the effect passes,
split by its `//@part` markers; the COMPOSITE part is built with noise.wgsl
too, for the caustic light). noise.wgsl holds the noise functions every
module shares (the 32-bit hash, the value and gradient noise, caustics_once):
one copy, so the paint, the strokes and the water draw the same noise.
  - STENCIL-THEN-COVER WITH 4x MSAA. kurbo flattens fills and expands strokes
    (caps, joins, miter limit, dashes) into a triangle fan; the fan's winding
    goes into the stencil's low 5 bits (wrapping), then a cover draw (the
    transformed local bounds) paints where the stencil says: non-zero by the
    count, even-odd by the parity bit. The top 3 stencil bits hold the clip
    depth (7 nested clips). A stroke thinner than one device pixel is drawn
    one pixel wide at a proportionally lower alpha.
  - CACHING. Outlines are flattened in the SHAPE'S OWN SPACE at a tolerance
    from the transform's scale (rounded up to a quarter octave) and cached
    under the elements' hash, the stroke style and that scale step, so a
    shape that moves, turns or scales a little reuses its fan. A draw that
    misses two frames running (a morph, a trim) is no longer stored until
    its key repeats at that draw's position (geometry that has settled is
    stored again). Fans are kept within a byte budget (32 MiB,
    CACHE_BUDGET_BYTES in build.rs), the least recently used dropped first,
    never one used in the frame just built; nothing is dropped for age
    alone. A FIXED-WIDTH stroke
    (VectorScene::stroke_fixed_width) is expanded in the reference space (the
    session's calibration x camera), so its fan is keyed by the shape AS
    TRANSFORMED: a still element reuses it, a moving one is stroked every
    frame (and the two-frames rule then stops storing it).
  - BATCHING. Consecutive fills whose device boxes do not overlap share one
    stencil draw and one cover draw.
  - GROUPS (push_layer). Normal blending at full alpha is only a clip (no
    offscreen target), unless the group holds a non-normal group (an
    isolation pre-pass keeps those offscreen); a group of one draw puts its
    alpha into the paint; any other group is drawn into an offscreen 4x
    target (canvas-sized, one per nesting level - the target window's size
    and place when content-sized targets are opted in, rendering/core/
    target_window.rs -, made on first use and again after a resize or a
    change of the window's size, cleared only where used; groups nest 3 deep, deeper ones
    are drawn as clips and counted "unsupported" in RenderStats) and
    composited per pixel (the mean of the 4 samples): fixed-function
    blending for the compose modes, and for a MIX mode a copy of the whole
    target below (WebGPU allows no partial MSAA copy) and vello's
    blend_mix_compose in sRGB-encoded values. Mix modes blend sRGB-encoded
    values (the W3C formulas, as NoSkia); normal blending is linear and
    premultiplied (the canvas host's convention).
  - PAINTS. Solid colours; gradients through a 512-sample ramp in a storage
    buffer (vello's make_ramp; straight interpolation for the session's
    gradient fills, as NoSkia; peniko's own choice, premultiplied by
    default, for peniko gradients; a fill's opt-in interpolation -
    with_interpolation - arrives as peniko's interpolation_cs, LinearSrgb /
    Oklab / Oklch, which make_ramp mixes premultiplied through the same
    function as painting::ColorMix, and the ramp cache's key includes it),
    at most 256 distinct ramps a frame, the
    two-point radial set-up from vello's draw_leaf.wgsl and the sweep from
    its fine.wgsl; images as Rgba8Unorm textures (sRGB bytes decoded in the
    shader, straight or premultiplied, BGRA swapped once), nearest or linear
    sampling, pad / repeat / reflect per axis.
  - THE FINAL STEP. The main 4x target is averaged onto the host's view over
    the drawn area. The layer never clears the view and draws over what the
    layers below drew.
  - THE TARGET WINDOW (rendering/core/target_window.rs, with the
    builder-level tests in tests_target_window.rs; opt-in through
    set_content_sized_targets, off by default): every internal target - the
    level targets and their stencils, the mix backdrop, the effect textures,
    the height record, the checkpoints - is the window's size; off, the
    window is the canvas every frame and every mapping reduces bit for bit
    to the canvas one. The view uniform is 32 bytes: the window's size and
    origin, then the output's size; vs_main / vs_particle / vs_stroke map
    through to_clip, fs_paint reads canvas_xy, and the final passes (the
    canvas view, the readback, a picture target) draw through vs_final in
    the output's coordinates. The window's origin is a multiple of 16 (the
    coarsest effect level), so effect texels stay aligned. The grow, slide
    and shrink rule is WindowRule::next, host-tested. These shader changes
    were validated with naga and drawn natively on Vulkan in both modes, but
    like every shader change they must still be proved in the browsers that
    matter (EVERY SHADER CHANGE IS PROVED IN A BROWSER above), in the
    default mode first, together with the checkpoint cache's proof. Every pipeline is made once per target format
    (CanvasRenderer::prepare).
  - PICTURES. An ImageShape or SpriteShape is a rectangle filled with an image
    paint placed by its source rectangle (pad extend), with an optional TINT
    (paint flag 4: four factors multiplying the straight sRGB values, alpha
    included, before premultiplying). A picture's texture is keyed by its
    pixels' blob, so clones share one upload.
  - THE RESIDENCY SWEEP (texture_ledger.rs, RESIDENCY; the decision is the
    host-tested sweep_choice). Pictures (ownership maps included), stroke
    sets' record buffers (and transitions'), and brush tips are swept EVERY
    frame by one policy (a live picture's texture is not: it belongs to its
    LivePicture): anything not drawn for more than 120 frames goes,
    and while what is held but not drawn this frame weighs more than 16 MiB
    (per kind), the least recently drawn of the entries not drawn in the
    last two frames go first. So a scene that makes a new 1 MiB picture
    every frame holds about 17 textures, not the 120 to 180 the old rule
    (unused over 120 frames, swept every 60) kept; a picture drawn every
    frame or every other frame is never dropped. Stroke CHECKPOINTS follow
    the same rule with their own budget (CHECKPOINT_RESIDENCY: 120 frames,
    128 MiB). The ledger also decides an ownership map's uploads (below).
  - LOOKS (scene_look.rs, set by DrawingSession::render_with): the paint
    override, the effects switch and the authored layers are applied while
    the session records into the VectorScene - at its fill, stroke, glyph,
    picture, noise, ownership, particle and stroke-set calls - so the scene
    itself never changes, and cleared after the render. Anything drawn
    inside a group composited destination-in / -out / -atop, source-in /
    -out / -atop, xor or clear keeps its colours (coverage, not paint). A
    picture's average colour (FLAT) is computed once per pixel blob and kept
    by the VectorScene (at most 512). A session's blend and opacity are one
    push_layer around the background and the layers; a soft wipe is the
    first render clipped plus one isolated group for the second, kept
    destination-in by a 9-stop smoothstep gradient (drawing_session_wipe.rs).
  - STROKE SETS (Op::Strokes, their own pipeline; strokes/stroke_gpu.rs's
    header comment holds the record and draw-block layouts - change the Rust
    and the WGSL structs together). One instanced draw per set: a triangle
    strip of 8 vertices per instance (the stroke's hull), instances 0..k
    where k is one past the last started record (a binary search on the
    CPU), stencil compared with the clip depth, premultiplied blending, 4
    samples, the empty hull fragments discarded. The records are uploaded
    once per set id (64 bytes each); per frame only a 256-byte-aligned draw
    block (the element's device matrix, the time, opacity, flags, boil, flow,
    the picked colour's parameters and the anchors' transforms) at a
    dynamic offset; its binding size follows from the header and the anchor
    limit and must stay within WebGPU's default uniform binding limit. The
    bind groups: 0 the frame's (view, paints, ramps); 1 the draw's textures
    (the tips array with its trilinear sampler, the colour source with its
    clamp-to-edge sampler; a 1 x 1 blank where none), made per (tips,
    source) pair and dropped after two unused frames; 2 the records (and a
    transition's target records); 3 the draw block. The picked colour and
    the colour rules run in the VERTEX shader, once per stroke vertex. A
    stroke's progress is exactly 1 from its end on (by a comparison, not the
    division), which is what lets the CPU know which strokes the GPU draws
    whole - the checkpoint cache depends on it.
  - THE CHECKPOINT CACHE (strokes/stroke_checkpoints.rs plans each frame,
    host-tested; gpu.rs splits the stroke draw): a checkpoint is a copy of
    the draw's own MULTISAMPLED target (all 4 samples; the targets have
    COPY_DST for it) at the point of the stroke draw, holding a prefix of
    the set whose every stroke has ended; restoring it and drawing the
    strokes after it repeats exactly the blends of the whole draw. The KEY,
    worked out after the build, covers the set, tips, colour source, the
    block apart from the time, the target level, the canvas size, the
    target window's origin and size (the canvas itself by default) and
    everything encoded before the set in the frame (a picture target's or
    an application texture's water makes it unique to the frame). The rule
    (pixel for pixel the same frame) was proved in Chrome at top level, in
    a faded group and on a finished layer: change nothing here without
    proving it again the same way (two layers drawing the same session,
    with and without the cache, their pixels compared through the testing
    readback over a schedule of plays, holds and seeks).
  - PICTURE TARGETS (rendering/picture_target.rs; gpu.rs's picture final
    pass): a to_picture layer has its OWN renderer and buffers (two scenes
    in one frame must not share write_buffer'd buffers), clears its picture
    and draws into it at the picture's size; the picture is an Rgba8Unorm
    texture of premultiplied sRGB-encoded colour made on first use and
    shared by every reader. All canvas layers share one encoder, so a
    picture layer below its readers gives them the same frame's picture;
    every AnimationLayer publishes the canvas frame number so that a late
    read is detected and reported once.
  - THE SURFACE FINISH, THE WATER AND THE EFFECT GROUP: a finished or
    watery layer is drawn through its effect group (the group its effects,
    frame operations and transition ride on). Just before a finished
    layer's composite, ONE height pass per finished layer (single-sampled,
    no stencil, additive, into a canvas-size R16Float record) draws its
    stroke sets again (strokes.wgsl fs_stroke_height); the composite
    (effects.wgsl fs_composite) then applies, in order, the refraction's
    read offset, the finish, the water's light (shading, caustics, glints),
    the reflection, the frame operations, bloom, glow, shadow, transition
    and alpha. The group's region grows by the refraction's reach and by
    the reflection's mirrored part. The ripple fields of a frame go into ONE
    storage buffer written once a frame (each field's live drops and swell
    waves), each group's header into its pass data; the shader's
    ripple_ring / ripple_water are a line-for-line transcription of
    water/ripple_math.rs `evaluate`, and the host test runs a CPU mirror of
    the WGSL over the frame's real records - keep the three in step. The
    pass-data layout (FxPassData in build.rs and FxPass in effects.wgsl) and
    the composite's bindings grow with each part (frame operations, finish,
    water): their layout is stated beside the structs; change both sides
    together.
  - MASKS are made by the session's encoding, not by the renderer: "inside a
    path" is a stencil clip; "outside a path" and a layer matte are the
    content in a group followed by a nested group composited destination-out
    (or destination-in) holding the path or the matte's elements - the
    isolation pre-pass keeps the content group offscreen. A layer's (or an
    effect's, or a faded group's) own group is used as the content group, so
    a mask costs one level, not two.
  - THE RENDERER'S EFFECT PASSES (effects.wgsl; build.rs plans them, gpu.rs
    runs them). An element, group or layer with DrawingEffects is a group
    (Item::PushEffects) always drawn into an offscreen 4x level target. At its
    pop, build.rs plans, over the REGION (the content's device box grown by the
    effects' reach, C#'s Reach rule, in whole pixels): RESOLVE (the 4 samples
    averaged into an Rgba16Float texture, transparent outside the content),
    then for the content blur, the glow and the soft shadow - each only when
    present - a BLUR at the LEVEL its sigma asks for (1, 2, 4 ... 16 canvas
    pixels per texel, so that the kernel reads at most 8 texels a side; a
    box-filter DOWN pass first when the level differs from its input's), as
    a horizontal and a vertical pass with the planes' Gaussian kernel (C#'s
    PlaneKernels.GaussianKernel, uploaded per frame), then the COMPOSITE into
    the target below (shadow at the offset, glow times its strength capped at
    full, content over both, times the element's opacity; premultiplied
    blending; the stencil clip of the target applies). Glow and shadow are
    made from the BLURRED content's coverage, as in C#. Every pass reads only
    texels it knows to be valid (zero elsewhere): the textures are shared by
    every effect of the frame, one per role and level, made on first use.
    The pass parameters live in one storage buffer indexed by the quads'
    paint field. RenderStats counts `effects` and `effect_passes`.
    MEASURED COST (Intel UHD 770, headless Chrome, timestamp queries around
    the 2D layer, a full-canvas group of 41 shapes; "none" is the same group
    drawn directly, "faded" the same group at 50 % opacity - an offscreen
    group without effects; radii in calibrated units, so twice as many pixels
    at 2560 x 1440; the GPU's clock as sampled during each case):
                     1280 x 720 (300-1,400 MHz)  2560 x 1440 (950-1,450 MHz)
      none            3.0 - 3.5 ms                10.7 - 11.4 ms
      faded           8.0 - 9.4                   12.3 - 12.4
      blur 4          11.5 - 12.9                 14.0 - 14.1
      blur 8          10.6 - 12.1                 12.8 - 13.1
      blur 24         10.0 - 11.8                 13.1 - 13.2
      blur 60         11.4 - 11.8                 12.7 - 13.1
      glow 24         11.8 - 12.1                 13.0 - 13.2
      shadow 24       10.4 - 10.9                 12.7 - 12.8
      blur 6 + glow 24 + shadow 24
                      12.1 - 12.4                 12.9 - 13.1
    READING IT: a full-canvas effect costs about what a full-canvas faded
    group costs plus 1 to 4 ms; the radius hardly matters (wide blurs run
    coarse); the 1280 x 720 figures are at the low clock the GPU keeps for a
    light load, so they are larger than the work (the same work at 2560 x
    1440, four times the pixels, takes about as long at a high clock). With
    the earlier limit of 24 taps a side (a blur of a few pixels at full
    resolution) a 2560 x 1440 blur 4 took 40 ms and all three effects 65 ms:
    that is why the limit is 8. Effects on small elements cost in proportion
    to their region. Passes per effect: resolve 1, each blur 2 (+1 box filter
    when it runs coarser than its input), composite 1 - a blur alone 3 to 4,
    glow or soft shadow alone 3 to 4, all three 9 to 10 (RenderStats
    effect_passes).
  - COVERAGE TEXT (Not in C#; text/text_rendering.rs - TextRendering,
    CoverageBackground and the limits -, rendering/text_backdrop.rs -
    TextBackdrop -, rendering/vector_scene_text.rs - the door
    VectorScene::draw_text_layout, coverage_runs and the recording of glyph
    runs, which TextShape, TextBlockShape and the render's override use -,
    and in rendering/core: glyph_build.rs, a child module of build.rs - the
    placement, merged glyphs and Op::Glyphs -, glyph_notes.rs - what lies
    under a run -, glyph_pages.rs - the atlas pages -, coverage_blend.rs -
    the edge correction, the CPU mirror of glyphs.wgsl -, glyph_gpu.rs and
    glyphs.wgsl - the pipeline, page textures and the shader;
    tests_coverage_text.rs and tests_coverage_review.rs). THE DESIGN: a run of
    glyphs is ONE scene item (Item::Glyphs: face, glyph, pen, em size, colour
    per glyph; the scene holds the faces), so it keeps its place among the
    other items and inside their clips and groups; the builder turns it, AT
    RENDER TIME, into instances of ONE Op::Glyphs (consecutive runs share the
    operation; one draw per atlas page) drawn in the level's ordinary pass by
    an instanced pipeline into the 4x target, stencil compared with the clip
    depth as every composite is, blended premultiplied "over". A quad
    covering whole pixels has full sample coverage, so all four samples get
    the value and the final average is the value: no blur; a clip edge
    through a quad stays anti-aliased (the stencil is per sample).
    THE PLACEMENT: a finite uniform scale with a quarter turn only
    (glyph_build.rs quarter_turn), else the run is drawn as outlines through
    the ordinary fill path (the builder's fallback; also a glyph above
    COVERAGE_TEXT_MAX_SIZE device pixels or larger than a page); positions
    rounded ONCE from each glyph's exact device pen (no rounding of the run's
    origin before it): in the run's upright frame the baseline to a pixel row
    and the pen to a quarter pixel, both half-way up (snap_pen), so a glyph is
    within half a pixel across and an eighth along of its exact place; a
    glyph whose outline box misses the canvas is skipped before it is
    rasterised; the mask rasterised upright through codebrix_webgpu's
    rasterize_outline (the Animation face's outline as OutlineCommands) and
    drawn turned by permuting the quad's texel corners (glyphs.wgsl: device
    corner k shows upright corner (k - q) mod 4), read with textureLoad, one
    texel per pixel. MERGED GLYPHS: glyphs of one run in one colour whose INK
    (the bitmap less its empty border) shares pixels with one of the 16
    glyphs before them are grouped (union-find); a group is one mask - its
    members' coverage texels, read from the atlas, combined a + b - a b, kept
    under a key hashing the members (face, glyph, size, step, place relative
    to the first) - so the edge correction is applied once, which is exactly
    the browser's glyph-by-glyph blend (correcting each glyph as if the
    background were under it missed it by up to 25/255 on coloured text).
    THE EDGE RULE (coverage_blend.rs states the maths; glyph_build.rs
    run_edges decides per run): PLAIN coverage where the run lies over the
    page through a transparent canvas - codebrix-webgpu's page_compose.rs
    writes the layers' pixels un-premultiplied, sRGB-encoded and
    premultiplied again, and the browser composites them over the page in
    encoded values, so a pixel of colour c at alpha a arrives as the
    browser's own blend; a correction there would be applied twice (73/255
    too dark at half coverage, black on white) -; CORRECTED for a background
    B where the pixel is blended in linear light: the fragment writes P, A
    such that P + lin(B)(1 - A) = lin(c a + B (1 - a)) in every channel. B
    for Auto (glyph_notes.rs says it in full): in a frame with coverage text
    the builder notes every draw's device box per group level (offscreen
    groups are levels) through grow_content, marking SOLID FILLS at least
    90 % opaque (NEARLY_OPAQUE) - colour, the part the rectangular clips
    show, and for a fill that is not a rectangle (build.rs device_rect) its
    path in the scene. For the run's box, from its level down: the topmost
    solid fill that HOLDS the box decides (a rectangle exactly; another
    shape when its box and clip hold the run's box and its path - winding by
    its fill rule, kurbo's exact winding - holds the box's four corners and
    centre); draws that only cross the box (strokes, lines, markers, text,
    fills not holding it) are passed over. No holding fill but something of
    the layer under the box -> the tint's white or black (in-layer, linear,
    colour unknown: never plain); nothing of the layer -> the renderer's
    TextBackdrop (Page -> plain, Color(c) -> c, Unknown -> the tint). Plain
    is written ONLY where nothing of the layer lies under the text: a draw
    that only crosses the text (the box's own outline, a gridline) must
    never send it to plain, which over in-layer content is the thin linear
    look. A uniform grid of 64-pixel cells per level lists every draw and,
    apart, the solid fills of each cell: a lookup reads the solid fills of
    one cell of the run and the draws of its cells, newest first, each list
    for at most SCAN_LIMIT (2,048) entries - a cell crowded beyond that
    answers "something under the text" (the tint); nothing is forgotten
    (optimised host build: 40,000 rectangles and one label 7.6 ms against
    5.9 ms as outlines; 30,000 markers in one cell and 50 labels 4.0 ms
    against 3.1 ms). A frame without coverage text does none
    of it (the notes, the clip boxes and the rectangle test are all gated on
    the scene holding glyphs). The backdrop: AnimationLayer from its
    CanvasFrame (target.alpha_mode and codebrix-webgpu's
    CanvasFrame::clear_color, a field added for this; TextBackdrop::
    of_canvas_frame), the control handle's setting overriding it;
    OffscreenRenderer: its set_text_backdrop, Unknown by default; a picture
    target's layer: Unknown. WHY NOT BLEND ON sRGB-ENCODED VALUES (a
    non-sRGB view of the targets for text, view_formats): the internal
    targets start transparent and are composited onto the canvas in linear
    light at the end, so text over the layer's transparent parts would get
    the linear look wherever the canvas is not transparent (an opaque canvas,
    a lower layer, an application's texture), and every switch to such a
    view is a render-pass break on the 4x targets (costly on tiling GPUs);
    the correction is exact over its B in one draw with no pass break, and
    where the page's own encoded compositing already gives the browser's
    blend the rule writes plain coverage. THE ATLAS (glyph_pages.rs): pages
    of codebrix_webgpu's GlyphAtlas in Alpha8 (256 growing to 1024 square),
    at most MAX_PAGES (4), the least recently used page not used in the frame
    emptied and reused under a new SERIAL (so a serial's texels never change:
    the checkpoint keys hash instances, serials and slots) and the same SLOT
    (glyph_gpu.rs keys textures by slot: the emptied page is written into the
    texture it had), extra pages of a frame that needs them dropped at the
    first frame that does not; a glyph larger than a page is refused before
    any page is made and the refusal remembered; glyph_gpu.rs writes only a
    page's dirty region, a whole page when it is new, grew or was reused.
    Everything (pipeline, textures, instance buffer) is made on first use: a
    renderer that never draws coverage text makes none of it, and a scene
    without coverage text is recorded and built exactly as before (the
    default-unchanged tests). THE RECTANGLE TEST (build.rs device_rect, used
    by clips, folded groups and the notes): one contour of exactly four
    distinct points that are the four corners of their box in cyclic order
    (a closing point back on the first allowed; it allocates nothing). It
    once took a closed triangle with its first point repeated, a bowtie, a
    degenerate (zero-width) rectangle and several contours for rectangles:
    a triangle clip whose box held the canvas was dropped. Those shapes now
    clip and draw through the stencil like every other shape; real
    rectangles are found as before (every existing test unchanged). The
    shader is proved in Chrome by the GraphicsDemo "coverage-text" scene
    (its pixel check of the layer) and its "on-the-page" page's patches (the
    page as composited; the sample's MAINTAINER-README).
  - THE TESTING READBACK (AnimationLayerControl::read_pixels_for_testing):
    the layer's own pixels of a coming frame, asynchronously; it exists only
    for the sample's run-checks (the owner's ruling: kept for testing only).

WHAT IS TAKEN FROM vello, AND HOW TO REFRESH IT. The crate takes code from
the vello crates vello_shaders 0.12.0 and vello_encoding 0.12.0 (Apache-2.0
OR MIT, used under Apache-2.0): blend.wgsl's mix and compose code COPIED
VERBATIM into composite.wgsl (from "// Color mixing modes" to the end, below
vello's copyright and SPDX lines); fine.wgsl's extend modes and its radial
and sweep gradient parameters TRANSLATED into paint.wgsl; draw_leaf.wgsl's
gradient set-up TRANSLATED into paint.rs; ramp_cache.rs's make_ramp ADAPTED
into paint.rs (f32 output instead of packed bytes). Inside fine.wgsl's sweep
code about ten lines are vello's "xy_to_unit_angle from Skia" (BSD-3-Clause).
Each file of ours says in its header what it holds from vello, and the
package's notices header lists every piece with its licence; keep the two in
step. vello is NOT a dependency and is not vendored: nothing waits for vello
releases. To take a newer vello's version of a piece (only on purpose, for a
fix or a feature): fetch that version's crates as crates.io publishes them
into a scratch folder outside the repository (never into the repository),
read their licence files and the file headers again, compare the pieces
above with ours, carry the change over (copied text stays verbatim; the
translations are ours), update the version in the file headers and in the
notices header, run the crate's unit tests, and check the "shapes" scene of
the GraphicsDemo "animation" application in a browser (its sample points
cover every fill rule, stroke, gradient, mix and compose mode, clip, group
and image).

WHAT THE UNIT TESTS OF codebrix-webgpu-animation COVER (on the host, run by
Animation.Tests from the materialized copy): every easing curve at several
points against values computed from NoSkia's formulas, Steps and the CSS
keyword curves, the cubic-bezier solver, ColorRamp's rounding, the
timeline's frames, timecodes, cues and markers (one from a named point of a
CanvasClock), playback (play, pause, seek, loop, speed, max step), the
canvas calibration, the paints and ramps and the radial set-up, the session
gradient fills against NoSkia's interpolation formula (straight sRGB and
straight alpha, a first stop past 0), the session's opacity group and the
render options and the background default, the renderer's CPU half:
batching, caching, folding of groups,
isolation, the mix backdrop, thin strokes, culling and the scale steps; and
TEXT with real fonts - the registry's rules and messages, kerning on and off,
a ligature as one cluster, UTF-8 byte offsets, tracking, alignment and bounds,
missing characters (the report, the advance, the three modes with Roboto,
whose .notdef is a box, and Open Sans, whose .notdef has no ink), a
right-to-left line, the glyph geometry key, and the debug overlay's lines and
its fail-soft rule; THE ANIMATION MODEL - float, point, colour and bool
tracks (per-segment easing by the later key, custom curves, holds, Loop and
PingPong time mapping, NaN and empty tracks), the transform matrix and
transformed bounds, the camera's matrix with parallax and its inverse,
bindings applied to elements, layers and the camera (and re-applied the same
when the time returns), the checks a binding gets when it is made, groups
(bounds, content colour, fading as one), time windows and animated shapes,
the layout's placement against a safe rectangle; and PATHS - lengths and
points of rectangles, circles, stars and several contours from C#'s start
points, trims (reversed, empty, wrapping on an open path and round a closed
one), trimmed and morphing path shapes, the morph's pairing, start and
direction matching and growing of a missing contour, and motion along a
path with and without facing along it; PICTURES AND SPRITES - buffers and
the BGRA swap, crops, grids (remainders, partial last rows, refusals), the
three playback modes' frame mapping and a sprite's frame as a function of the
time (C#'s 1e-6 nudge, a delayed hold, a fixed index); MASKS AND EFFECTS -
the Gaussian kernel against C#'s formula, the reach, the level a wide blur
runs at, Measure's radius scale and shadow offsets (fixed in the scene,
turning with the element, a stretch, the camera's roll), the device
parameters, the planned passes of an effect group and its region, and the
effect, frame-index and tint bindings (a negative radius from a track counts
as 0; effects start from NONE); TEXT BLOCKS, CAPTIONS AND STAGGERS
(text/layout_tests.rs, captions/tests.rs, models/stagger_tests.rs: NoSkia's own
tests' values and values from its formulas with the shaped advances - line
breaking, wrapping, alignment, justification, trimming and ellipses, runs,
pieces, lookups, text along a path, reveals, the SRT and WebVTT parsers, the
presenter's placement against the frame and in a guide, the stagger tracks);
COMBINED BINDINGS, FORMATIONS, QUERIES AND SAFE AREAS
(models/tests_step12.rs, formations/tests.rs, planes/tests.rs, safe_areas/tests.rs, paths/tests_queries.rs: pinned to NoSkia's own output -
formations, orders and ties, schedules, falls and spirals, mask distances,
noise, the flattening, the queries, combined bindings and their order, rolls
and trains, safe-area guides, the check and the overlay's plan); PATH
COMBINING (paths/tests_combine.rs: areas worked out by hand from NoSkia's
rules - the four operations, differing fill rules, combine_all, simplify, stroke
outlines with each cap and join and NoSkia's chord counts, dashes, dots,
inflate and deflate, the grid, the messages); and THE DRAWING HALF
(shapes/tests_text_block.rs: what a block, a reveal, an outline, merged
overlaps, captions and the overlay record, and the reveal, stagger and
text-along-a-path bindings); and, beyond NoSkia (no C# reference: values
from the design's formulas, the counts and layouts the GPU half is handed,
and CPU mirrors of the shaders' arithmetic), the const easing curves,
RenderStats' timings, variable fonts with the real variable Roboto (its
axes, advances and outlines per weight, the refusals), fixed-width strokes
and the SVG reader's vector-effect, the session's blend and opacity, the
looks, the effects switch, the exceptions and the coverage rule, wipes,
ownership uploads through the texture ledger, the sketch helper, and the
painterly and water areas listed under PIXEL PLANES, THE GPU HALVES AND THE
PAINTERLY PLAYBACK below; and COVERAGE TEXT (rendering/core/tests_coverage_text.rs, with
Roboto: the edge correction against a browser's sRGB-value blend for every coverage level -
black and greys over white, light text over black, coloured text over coloured and mid
backgrounds, within 1/255 in every channel - and against the alpha-only curve of grey text; the
background a colour implies; quarter turns, pen snapping, a turned mask equal to the turned
glyph's own coverage and the shader's corner mapping; whole device pixels at ratios 1, 1.25 and
2 from one session; quarter-pixel steps and the run's snapped origin; the atlas pages - packing,
growth, the least recently used page reused, never one used in the frame, extra pages dropped
later, a refused oversize glyph -; every fallback; order and clips; the automatic background;
the render's override; a still scene rasterising nothing; a new face never meeting old glyphs;
and that the default records and builds exactly what it did before; and tests_coverage_review.rs:
plain coverage over the page through a transparent canvas against page_compose's arithmetic and
the browser's blend, the canvas backdrop, an in-layer rectangle against a later shape over it,
rectangles in and under an offscreen group, a fade's group, a background under 600 rectangles and
the cost of 40,000, the rectangle test (a closed triangle, a bowtie, two contours), the pen snap
either side of the origin, runs off the canvas and at no number, a glyph larger than a page, the
correction where luminances meet, merged glyphs against the browser's glyph-by-glyph blend, a nearly
opaque box, a page's slot kept on reuse, a scene's coverage runs, and the background a holding
fill gives through what only crosses the text - a box and its own outline, gridlines and series
lines over the plot background, legend entries in and out of a legend box, a pie slice, a label
partly on a bar, a line alone (the tint, never plain) and a cell crowded beyond the scan limit
with its cost). THE TEST FONTS are not in the crate (OFL fonts may never
be in a package or a crate, and the crates use only fonts that ship in a
CodeBrix.* NuGet package): they are
tests/CodeBrix.WebPlatform.WebGpu.Animation.Tests/Fonts/ (Roboto - the
static Roboto-Regular.ttf and the variable Roboto.ttf, which the
variable-font tests use, beside the one Roboto OFL.txt - and Open Sans with
its OFL.txt; both families unchanged from the owner's
CodeBrix.Platform.Fonts.* repositories), copied beside the test assembly; Animation.Tests
passes their folder to `cargo test` in the environment variable
CODEBRIX_ANIMATION_TEST_FONTS and checks that the text tests ran. Without the
variable the tests look for that folder from the crate's place in the
repository and skip (with a line saying so) when it is not there. THE LOTTIE
TRIAL FILES are not in the crate either (the crate travels inside the package;
only small hand-written files sit in src/lottie/test_files): the three large
invented trial files and the sample's own features file are the GraphicsDemo
sample's assets (samples/GraphicsDemo/backend/GraphicsDemo.Assets/Lottie),
which Animation.Tests copies beside its assembly and passes to `cargo test`
in CODEBRIX_ANIMATION_TEST_LOTTIE, checking that the Lottie tests ran;
without the variable those tests print "SKIPPED: no Lottie trial file" and
pass. What needs a GPU -
pipelines, drawing, the readback - is proved by the sample's "animation"
application in headless Chrome (each scene drawn, moving and still while the
clock is paused, and the "shapes" scene's sample points through the testing
readback; its MAINTAINER-README.txt says how) - and so, for this round's
GPU work, are the stroke sets, the colour pickup, the finish's height pass,
the checkpoint copies (pixel equality with the cache on and off) and the
water, each first run in headless Chrome with the device's WebGPU errors
read every frame (THE ANIMATION CRATE: every shader change is proved in a
browser).


PIXEL PLANES, THE GPU HALVES AND THE PAINTERLY PLAYBACK
  THE CPU HALVES are checked value for value against NoSkia's
  own output (planes/tests_reference.rs and painting/tests_reference.rs assert hashes of what a
  reference program running the NoSkia package printed; planes/tests_planes.rs and
  painting/tests.rs carry NoSkia's own tests with their stated values). Do not "tidy" that code:
  a changed loop order changes the hashes. Everything there is ONE thread.
  THE STROKE BAND of the hard-edged rule is path_clipper::stroke_band_pieces: NoSkia's stroker's
  pieces WITHOUT their union (filled non-zero they cover the union's area; the union would round
  crossing points differently). The Gaussian kernel of the effects is the planes' one
  (effect_sizes::gaussian_kernel forwards to plane_kernels::gaussian_kernel).
  THE GPU HALVES (rendering/core), each a small addition to the existing renderer:
    - FRAME OPERATIONS AND TRANSITIONS ride on the EFFECT GROUP of a layer: EffectParams gained a
      `frame` part (FrameParams) and FxPassData vectors of its own (as later the surface finish's
      `finish` part and the water's `water` part did; the layout is stated beside FxPassData in
      build.rs and FxPass in effects.wgsl); the effect composite
      (effects.wgsl fs_composite) applies the tone curve, gamma and vignette to the straight sRGB
      colour, adds a bloom (a blur of the content planned into the glow's texture - so a layer with
      a glow draws no bloom), and weighs the result by the transition (dissolve, wipe, fade through
      a colour). A layer in a transition composites over its whole frame (the region is grown to
      the frame). Slides and pushes are not passes: the session shifts the layers by whole device
      pixels inside a clip of the frame (drawing_session_transitions.rs).
    - NOISE is a paint kind (KIND_NOISE, paint.wgsl noise_value): evaluated per fragment in the
      shape's calibrated space, mapped through a gradient ramp slot. 32-bit hashing, so NOT the CPU
      pattern for the value and gradient kinds; the planes' parameters and octave rule. THE CAUSTICS
      KIND (DrawingNoiseKind::Caustics, paint mode bit 4, noise.wgsl caustics_once /
      caustics_cell_point) has no C# original, so its CPU code (planes/drawing_caustics.rs) IS the
      GPU arithmetic - f32, the shared 32-bit hash painting::color_rules::noise_hash, the seed's LOW
      32 bits (NoiseShape passes `seed as u32` for this kind; the other kinds keep their xor fold) -
      and both draw the same pattern. Its constants are shared between the two files: change them
      together.
    - PARTICLES are one operation (Op::Particles) drawn by their own pipeline: instance data
      (centre, the disc's two device axes, colour, softness; 48 bytes), a quad per instance from
      the vertex index, the stencil compared with the clip depth as every composite is, the fade
      and the edge's anti-aliasing in the fragment shader (fwidth).
    - OWNERSHIP MAPS are a paint kind (KIND_OWNERS) over an ordinary picture: the map's owner
      numbers (index + 1 in R G B, 0 = nobody) and, in the rows below, the colours; the shader
      looks the colour up with textureLoad and softens the boundary over 3 x 3 (weights of a
      sigma-0.8 Gaussian cut at radius 1). OwnershipShape::new makes a new picture (a whole
      upload); OwnershipShape::with_colors shares the picture of owner numbers and sends ONLY ITS
      COLOUR TABLE (the map's width x ceil(elements / width) rows x 4 bytes, written into the
      existing texture at row = map height). The rules are decided by the CPU-side ledger
      (texture_ledger.rs) that gpu.rs follows; two colourings of one map in one frame need two
      textures (all of a frame's uploads land before its draws). Measured before the change: every
      colours-only change of the sample's 560 x 420 map uploaded 943,040 bytes, where its colour
      table is 2,240.
    - Plane masks are a picture (white, alpha = the plane's bytes) composited destination-in (or
      -out) over the masked content, the same place as a layer matte.
  THE REPORTS: an unknown matte layer name goes into the session's report list once
  (DrawingSession::take_reports). The device's shared WebGPU error queue cannot take it: its
  publish is crate-internal to codebrix-webgpu, and a new public method there would mean a new
  codebrix-webgpu version, which the Graphics crate's exact pin would then conflict
  with. An application shows or logs the reports beside the device's errors.
  WHAT THE TESTS COVER: rendering/core/tests_gpu_half.rs (noise paint, the particles operation,
  frame parameters, transitions' recorded items, brushstrokes painting on, the ownership
  picture's layout), effects/tests_step9.rs (plane masks, the matte report), images/tests_png.rs
  (one small PNG constant through from_png, and the picture-pixels form - the PNG rules
  themselves are tested in codebrix-webgpu, whose decoder from_png calls), images/tests_jpeg.rs
  (from_jpeg on a 336-byte greyscale JPEG constant, codebrix-webgpu's fixture made from
  synthetic pixels), rendering/core/tests_ownership_upload.rs (a colours-only change uploads the
  colour table and nothing else, through the session and the renderer's CPU half over several
  frames; the ledger keeps and evicts), rendering/core/tests_strokes.rs and strokes/tests_gpu.rs
  (the stroke operation, the record and draw-block packing, CPU mirrors of the shader's outline,
  tip, boil and flow arithmetic, the sweep policy), strokes/tests.rs (records and sets),
  strokes/tests_color_gpu.rs (CPU mirrors of the stroke shader's pickup and colour rules against
  ColorRules::apply_float and the Oklab mixing, within float rounding), strokes/tests_checkpoints.rs
  and rendering/core/tests_checkpoints.rs (the plan of each frame, the refusals, the keys),
  strokes/tests_morph.rs (pairing, slots, the interpolation, the two orders),
  painting/tests_fields.rs, tests_timeline.rs and tests_color.rs (direction fields - a stroke's
  two tips and middle on one circle on a circular field -, guides, detail maps, layouts, the
  timeline's schedule and cues, colour mixing and the rules), effects/tests_surface_finish.rs (the
  finish's checks, pass data and CPU mirrors of the weave and shading), water/tests.rs (the ripple
  field: the front, trough and crest each at its true place, rain windows, walls, the cap, the
  exact Laplacian, the same water however a time is reached), planes/drawing_caustics.rs's own
  tests (the range, no seams, 3 x 3 cells against 5 x 5, the seed's low 32 bits, the shader's
  values), water/tests_water_gpu.rs (a CPU
  mirror of effects.wgsl's water code over the frame's real records, EQUAL to
  RippleField::height_at / slope_at / focus_at; region growth, nesting, the reflection),
  paths/tests_fixed_width.rs and paths/tests_sketch.rs, drawing_session_looks_tests.rs (blend and
  opacity, the looks, the effects switch, the coverage rule, wipes and their nesting cost).
  WHAT ONLY A BROWSER PROVES: everything the GPU does - every pipeline and shader actually
  compiling in a browser, the drawn pixels, the colour-table write into an existing texture, the
  stroke draw, the height pass, the checkpoint copies and their pixel equality, the water's per
  pixel evaluation, a picture target read the same frame, an application's texture bound as a
  source. The host tests prove the decisions, the counts, the layouts and the arithmetic (through
  the CPU mirrors); they cannot run a GPU. So every WGSL change is run in Chrome as well as
  validated by naga (in a scratch checker): naga accepts things Chrome rejects (THE ANIMATION
  CRATE above).
  CPU TIMINGS (a native release build, one thread, 1280 x 720; a browser is
  slower): plane arithmetic 0.2-0.7 ms; an image blur 22-30 ms; an image bloom 14-26 ms; noise
  fills 15 ms (2D, one octave) to 107 ms (3D, four octaves); transitions of images 1-4 ms; an
  ownership scene re-coloured every frame 27 ms (5.7 ms at 560 x 420); one keyframe painting
  14.5 ms; a dissolve between keyframes 3.9 ms. Hence the GPU halves.
  MEASURED IN THE BROWSER (headless Chrome on this laptop's integrated GPU, the sample's scenes at
  1280 x 720, 120 frames each from requestAnimationFrame timestamps): every pixel-plane and
  painterly scene holds 60 fps (mean 16.7 ms, worst 16.8 ms, none over 20 ms). Before the colouring moved to the
  GPU the "ownership" scene (two 560 x 420 maps made and coloured on the CPU every frame) measured
  mean 26.9 ms, p95 50 ms, 49 of 120 frames over 20 ms; with OwnershipShape 16.7 / 16.7 / 0. The
  "motion-blur" scene's 32 Plus-composited groups measured mean 49 ms while each group's shape was
  the whole canvas (a compose other than source-over composites its WHOLE shape) and 16.7 ms with
  the groups kept to their panels - give such groups the smallest shape that holds them.


LOTTIE IN THE ANIMATION CRATE
=============================
src/lottie/ of codebrix-webgpu-animation reads a Lottie document's
JSON through velato 0.12.0 (DEFAULT FEATURES OFF: its `vello` feature is never
turned on) and plays it as an element of a session. It is built in two halves,
as the other areas are: THE DATA HALF (document_check.rs - the crate's OWN pass
over the JSON before velato reads it, with precomp_cycles.rs - its cut of
precomposition cycles; drawing_lottie.rs; recording_sink.rs -
velato's RenderSink onto a plain-data LottieDrawList; group_folding.rs; the
playback options, ranges and markers) and THE DRAWING HALF (lottie_element.rs:
DrawingSession::draw_lottie, ShapeKind::Lottie, DrawingShape::as_lottie, and
the list mapped command by command onto VectorScene - groups with their blend
mode, clips, non-zero fills, strokes, pictures for image layers whose pixels
the application handed over with DrawingLottieShape::set_image). The element
evaluates its document at the session's time in every frame; velato's
Renderer is scratch storage only (a RefCell inside the shape; a clone gets its
own). Markers become the clock's named points through
DrawingLottieShape::marker_times.

velato is third-party and used EXACTLY as published. Its importer panics, and
its reader refuses whole files, on ordinary content (the list is in
AGENT-README.txt, LOTTIE ANIMATIONS); the pass prevents every case found and
reports it; tests_load.rs runs velato ALONE on three such documents and sees
it panic - if a newer velato stops panicking, that test says so. What the
module draws, approximates and leaves out is listed exactly in AGENT-README;
report() names what a given file uses that is not drawn as written. dotLottie
archives are not read (the backend unpacks them).

velato's renderer also has NO GUARD against a precomposition that holds itself
(directly or through other precompositions): it enters it again without end -
work that doubles at every level when two layers hold it, or a stack overflow.
precomp_cycles.rs cuts every such cycle in the JSON, before velato reads it, by
the rule of the .NET CodeBrix.Imaging.Drawing Lottie renderer: a precomposition
already being drawn on the current path is not entered again. The rule depends
on the path and velato's model has none, so the pass points precomposition
layers at copies of the precompositions, one per set of open precompositions
that matters to each (at most MAX_COPIES; past that, further entries are cut),
and a cut layer names an asset id that does not exist (velato draws nothing for
it, its masks and matte still applied, as in .NET). A document without a cycle
gets no copy and no change. tests_precomp_cycles.rs keeps every test BOUNDED
(precomposition layers that start a frame early and end at frame 60, so
velato's recursion stops by time; a sink that stops velato after a fixed number
of layers; the one unbounded-in-time document checked for a cycle before it is
drawn) and runs velato ALONE on the cyclic documents to show the flaw is still
there - if a newer velato guards itself, that test says so.

The tests: tests_load.rs, tests_playback.rs, tests_draw.rs (the data half,
values computed by hand from the JSON), tests_precomp_cycles.rs (above) and
tests_element.rs (the drawing half: one renderer call per command, the
element's transform and opacity, image pixels, Hold, markers on a CanvasClock,
the sample's features file).


NOTICES
=======
THE ROOT THIRD-PARTY-NOTICES.txt is packed into every package, so it is short
and written by hand: what the LICENSE covers, an entry for each set of
vendored crates a package carries (wgpu, glam, png, zune-jpeg, harfrust and
ab_glyph_rasterizer in the WebGpu package; the gltf crates in the Graphics
package; kurbo and peniko, i_overlay, usvg and velato in the Animation
package) with a
pointer to the GENERATED notices that travel with them, an
entry for each outside source of a first-party crate (vello and Skia in the
Animation crate's renderer; the tone-mapping curves and the .hdr decoder in
the Graphics crate), the fonts of the tests and the sample, and the glTF
sample models of the reference converter's tests. Never paste generated
text into it. Test material that is never packed (fonts, models) is listed
there too, with its licence.

THE GENERATED FILE Rust/notices/THIRD-PARTY-NOTICES-WebGpuCrates.txt is the
hand-written header notices-header-WebGpuCrates.txt plus what the gate's
licence audit produces (`LibraryChecker notices --write`); edit only the
header. It is packed into the WebGpu package and handed to applications by
WebGpuCrates.ReadNotices. After regenerating, read the difference.

GLAM'S ATTRIBUTION. glam's ATTRIBUTION.md names code ported from DirectXMath,
Realtime Math and GLM, each under the MIT License. The notices generator does
not read ATTRIBUTION.md, so those three notices are carried, verbatim, in the
hand-written header; keep them there while glam is vendored, and re-read the
file when glam is upgraded. codebrix-webgpu is named in the header as
first-party and is not listed. The same header carries the paragraphs PNG
FILES (png and its tree, png's public-domain Paeth predictor, zlib-rs carried
but not compiled and the test PDF it carries) and JPEG FILES (zune-jpeg and
zune-core, and the stb_image material zune-jpeg names) and TEXT (harfrust,
read-fonts and font-types with the HarfBuzz credit and read-fonts' Adobe
Glyph List kept off; ab_glyph_rasterizer with the font-rs and stb_truetype
code it names; and the Unicode License V3 text verbatim for the Unicode
data in harfrust's tables - the gate demands these, WebGpuNoticesCheck).

THE ANIMATION PACKAGE'S NOTICES,
src/CodeBrix.WebPlatform.WebGpu.Animation/Rust/notices/
THIRD-PARTY-NOTICES-WebGpuAnimationCrates.txt, are GENERATED like the WebGpu
package's: the hand-written header notices-header-WebGpuAnimationCrates.txt
(the crate is ours; the code its renderer takes from vello, used under
Apache-2.0, and the ten lines inside it that vello marks as Skia's, with
Skia's BSD-3-Clause text verbatim - the gate demands it; a credit for
kurbo's cu2qu port; part D, a pointer to the WebGpu package's notices for
harfrust, read-fonts and font-types (that package's crates, whose header
carries their entries and the Unicode licence); and parts E to G on path combining (i_overlay and its crates, the licence texts
of the two that publish no licence file, libm's source notices), SVG
documents (usvg and its tree) and Lottie documents (velato and serde_repr))
plus
the licence audit of the package's OWN third-party crates (`LibraryChecker
notices --write`); the crates it shares are listed in the WebGpu package's
or the platform's notices, not here. Edit only the header. It is handed to
applications by AnimationCrates.ReadNotices.

THE GRAPHICS PACKAGE'S NOTICES,
src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/notices/
THIRD-PARTY-NOTICES-WebGpuGraphicsCrates.txt, are GENERATED like the
Animation package's: the hand-written header
notices-header-WebGpuGraphicsCrates.txt (the crate is this repository's
own; its dependencies' notices come with the WebGpu package and the
platform; the three tone-mapping sources and the .hdr decoder's source with
their licences - the BakingLab MIT text verbatim, as that repository's
LICENSE has it; and part 5 on the glTF crates: gltf, gltf-json and
gltf-derive, gltf-derive's validator_derive notice, lazy_static, inflections
and its carried script) plus the licence audit of the package's OWN
third-party crates (`LibraryChecker notices --write`). Edit only the
header. It is packed beside the archive and handed to applications by
GraphicsCrates.ReadNotices. Nothing taken from another CodeBrix repository
gets an entry (the owner's rule), only what that repository took from
outside.

The root LICENSE covers the code written here. Do not describe the
repository as "Apache-2.0" without that qualification anywhere.


GIT AND THE VENDORED FOLDER
===========================
Two things would silently break a clone, so the repository guards against
both:
  - LINE ENDINGS. .gitattributes keeps text files LF everywhere (so a
    Windows clone is no problem), declares the binary types, and marks the
    three vendor trees (src/CodeBrix.WebPlatform.WebGpu/Rust/vendor,
    src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/vendor and
    src/CodeBrix.WebPlatform.WebGpu.Animation/Rust/vendor) `-text`, so git
    never touches a byte in them (some upstream files have Windows line
    endings, and their checksums cover the exact bytes), and the reference
    converter's test model packs
    (tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests.GltfReference/Models)
    the same way (model files kept exactly as obtained).
  - IGNORED FILES. The last lines of the root .gitignore un-ignore
    everything inside the three vendor trees, one line each, because a
    general ignore rule (bin/, debug/, *.log ...) would otherwise hide a
    file a vendored crate needs. The gate asks git and fails if any such
    file is ignored. Check by hand with `git status --ignored --porcelain`:
    nothing inside a vendor tree may be listed. Keep those lines LAST (a new
    vendor tree adds its line there).

Never commit: any `target` folder (the three crate sets', codebrix-webgpu's,
codebrix-webgpu-graphics' and codebrix-webgpu-animation's), the three
first-party crates' Cargo.lock, bin/ and obj/; the .gitignore at the
repository root covers them. What the GraphicsDemo sample's builds write
needs no rule there: every folder the platform's build writes into a
frontend (platform/vendor, platform/codebrix-webplatform, src/generated,
.cargo, assets/generated, target) and the backend's frontend-built/ holds a
.gitignore of its own that ignores the folder (a `cargo clean` removes
target/'s, and the next materialize writes it back); the root .gitignore has
no GraphicsDemo lines (the sample's MAINTAINER-README.txt says what is
build output).


THE PLATFORM'S PACKAGES
=======================
The CodeBrix.WebPlatform packages are PACKAGES, never projects or source:
this repository never builds against the platform's source tree. They are
PUBLISHED packages and come from nuget.org only, like every other package:
there is no local package feed (no nuget.config, no folder of local .nupkg
files, no RestoreAdditionalProjectSources), and nothing here ever names a
platform version that nuget.org does not serve. Their version is set in:
  - the Core pin of the three library projects (exact: Version="[...]");
  - every FrontendBuilder reference: the maintainer tool's project and the
    test projects that reference it;
  - WebPlatformPackageVersion in samples/GraphicsDemo/build/
    GraphicsDemo.BuildFrontend/GraphicsDemo.BuildFrontend.csproj and
    samples/GraphicsDemo/backend/GraphicsDemo.Api/GraphicsDemo.Api.csproj.
All of them name the ONE version the platform's packages were published at.

WHEN THE PLATFORM IS REPUBLISHED: set the new version in all of those,
re-vendor the three crate sets from the new release's crates (`LibraryChecker
revendor --plan`, then `LibraryChecker revendor`, THE MAINTAINER TOOL), set
codebrix-webplatform-types in codebrix-webgpu's Cargo.toml to the version
the new FrontendBuilder carries (the gate's first-party group says so),
run the gate, and rebuild; then publish this repository's three packages again (their Core
pin is exact) and set their new version in the sample (THE SAMPLE'S
PACKAGES, below).


THE SAMPLE'S PACKAGES
=====================
samples/GraphicsDemo takes this repository's three packages, like the
platform's, as PUBLISHED PACKAGES from nuget.org only. There is no local
package feed: no nuget.config, no temp-packages/ and no
RestoreAdditionalProjectSources, here or in the sample. Their
ONE version is set in WebGpuPackageVersion in
samples/GraphicsDemo/build/GraphicsDemo.BuildFrontend/GraphicsDemo
.BuildFrontend.csproj and in
samples/GraphicsDemo/backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj
(the two must name the same version).

WHEN A LIBRARY OF THIS REPOSITORY CHANGES, the sample does not see it until
the three packages are built again: publish them from ONE build
(PACKAGING AND PUBLISHING) and wait until nuget.org serves all three, then
set the new version in both of the sample's project files, and build and
test the sample. If a crate's version changed, the sample's next build brings
its two marked Cargo.lock files in step by itself and says so (THE
FIRST-PARTY CRATE, ITS VERSION); check that line in the build's output.
A crate published AGAIN under the SAME crate version (its content changed
between two releases of the packages while its version stayed) is not
rebuilt by cargo: it treats a vendored name and version as unchanging and
keeps the earlier build in the frontend's target folder, so the sample's
build then fails on what the new code added (or, worse, runs the old code).
Bump the crate's version when its compiled content changes; otherwise
delete that crate's build output - for the Animation crate
samples/GraphicsDemo/frontends/animation/target/
wasm32-unknown-unknown/wasm-release/build/codebrix-webgpu-animation (the
frontend's target/ ignores itself in git; a `cargo clean` removes its
.gitignore and the next materialize writes it back) - and build again.

CHECKING A CHANGE IN THE BROWSER BEFORE IT IS PUBLISHED (a shader, the memory
on the graphics card). The sample itself never takes the libraries as
projects. Copy samples/GraphicsDemo to a scratch folder OUTSIDE the
repository (without target/, bin/, obj/, platform/, src/generated/ and
frontend-built/), and in the COPY's build program replace the three
PackageReference lines of this repository's packages by ProjectReferences to
the three library projects in src/; run it there with --artifacts-path
<another scratch folder>, so that nothing is written into the repository. The
libraries' output brings the crates archives as the packages do. An option
the published packages do not have yet is switched on in the copy only. A
crate changed at an unchanged version is not rebuilt (above): delete its
entries from the copy's target folder before each build.


PROVENANCE AND VENDORED SOURCES
===============================
The assemblies contain no third-party source. The repository CARRIES
third-party code outside the assemblies: the vendored crates in
src/CodeBrix.WebPlatform.WebGpu/Rust/vendor, shipped in the WebGpu package
as an archive, in src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/vendor,
shipped in the Graphics package's archive, and in
src/CodeBrix.WebPlatform.WebGpu.Animation/Rust/vendor, shipped in the
Animation package's archive, each recorded in its package's generated
notices (NOTICES above). The test material that is never packed - the
fonts of the WebGpu and Animation tests and the glTF sample models of the reference
converter, each with its licence file - is listed in the root
THIRD-PARTY-NOTICES.txt. codebrix-webgpu-animation, shipped in the
Animation archive, is first-party; the code its renderer takes from vello
(and the few lines of it that vello took from Skia) is listed in the
Animation package's notices header.
codebrix-webgpu, shipped in the same archive, is first-party, and so is
codebrix-webgpu-graphics (shipped in the Graphics package's archive), whose
WGSL is copied from the owner's own C# library (THE WGSL COPY) with our own
additions and shaders, and whose three tone-mapping curves and .hdr decoder
are listed in the Graphics package's notices.


CODING CONVENTIONS
==================
.NET
  - Target net10.0. Nullable reference types are OFF: never '?' on a
    reference type, never the '!' operator. Value-type nullables are fine.
  - No <ImplicitUsings>, no global usings. Every file lists its own usings at
    the top, System.* first, then the rest alphabetically; no usings below
    the namespace line.
  - File-scoped namespaces. One type per file. Sources in sub-folders that
    match their namespaces; Internal/ for internal helpers.
  - XML doc comments on every public and protected member.
  - Each packable library has InternalsVisibleTo.cs at its project root
    naming its test project.
  - Tests: files named <ClassUnderTest>Tests.cs; methods
    MemberName_snake_case_description or snake_case_description;
    multi-statement tests carry //Arrange //Act //Assert comments and
    single-statement tests are expression-bodied; assertions in the
    SilverAssertions fluent form; TestContext.Current.CancellationToken
    passed wherever xUnit asks for it.

Rust (codebrix-webgpu)
  - A `//!` comment at the top of every file saying what it is; a doc
    comment on every public item; errors and messages that say what to do.
  - Edition 2021; every dependency at an exact version (THE FIRST-PARTY
    CRATE); no JavaScript, no wasm-bindgen snippets, no CSS class names.
  - 0 warnings from `cargo check --target wasm32-unknown-unknown` and from
    its unit tests on the host; CPU-only logic in its own module with
    `#[cfg(test)]` tests, so that it is tested on the host.

Documentation
  - AGENT-README.txt is consumer-only and carries NO version numbers and no
    counts.
  - README.md follows the family template: no upstream references, no
    versions, sizes or dates that go stale, no history.
  - Describe policy, not counts that change.
  - Plans and status records do not belong in the repository.


NOTES
=====
  - The family's document collector reads README-INDEX.txt; keep every path
    it lists real.

================================================================================
END OF MAINTAINER-README
================================================================================

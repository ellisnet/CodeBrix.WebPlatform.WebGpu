================================================================================
UPGRADE NOTES: kurbo and peniko (the Animation package's crate set)
================================================================================

Read the generic procedure, UPGRADING A VENDORED LIBRARY in the
MAINTAINER-README.txt at the repository root, and the wgpu notes
(src/CodeBrix.WebPlatform.WebGpu/Rust/vendoring/wgpu/UPGRADE-README.txt), first.
This file holds what is particular to the Animation package's crate set.

WHERE THEY COME FROM
--------------------
The `kurbo` crate (https://crates.io/crates/kurbo: curves, flattening, stroke
expansion with joins, caps and dashes) and the `peniko` crate
(https://crates.io/crates/peniko: brushes, gradients, images, blend modes,
fill rules), both from the Linebender project, both "Apache-2.0 OR MIT"
(Apache-2.0 is used). kurbo was approved by the owner by name; peniko is the
version velato brings (it is inside velato's approved tree, and the owner was
told that our renderer uses it directly). They are NOT patched: each crate is
in ../../vendor exactly as crates.io published it (`cargo vendor
--versioned-dirs` form, one name-version folder per crate, each with its
.cargo-checksum.json).

Only stable releases are used. A new version of either is a new crate set:
the owner approves it first, and the licence files of every crate new to the
set are READ before it is vendored.

WHAT IS PINNED
--------------
../../animation-crates/Cargo.toml (the crate set) names kurbo and peniko at
exact versions with their default features (std). Its Cargo.lock fixes every
other crate. The first-party crate ../../codebrix-webgpu-animation names the
same two versions exactly (the gate's first-party group checks that each is a
version the vendored crates carry).

HOW THE VENDORED SET IS DERIVED
-------------------------------
Unlike the WebGpu package, the Animation package vendors ONLY THE CRATES IT
ADDS: its bundle holds only what it adds (the owner's rule for the Graphics
and Animation packages). So ../../vendor holds the crates of the crate set's
Cargo.lock that neither the platform's crates nor the WebGpu package's vendor
folder carries; every other crate of the lock must be carried by one of them
at the same version, with its master's checksum (the platform's copy before
the WebGpu package's). The gate derives the set that way (`LibraryChecker`,
groups `vendor` and `platform`).

Because the folder holds only those crates, cargo cannot resolve the crate
set from it alone. The gate's licence audit builds a temporary merged source
(this package's crates, and the shared ones from their masters: unpacked from
the platform's archive when the platform provides them, else copied from the
WebGpu package's vendor folder) - which is also what an application's vendor
folder holds after Materialize.

THE LOCK IS RESOLVED AGAINST ITS MASTERS
----------------------------------------
Every crate of the set that an upstream package provides is that package's -
its MASTER copy (the master-copy rule, the MAINTAINER-README.txt at the
repository root, VENDORED SNAPSHOTS): the platform's copy when the platform
provides the name, else the WebGpu package's (its vendor folder,
src/CodeBrix.WebPlatform.WebGpu/Rust/vendor, which its archive is written
from). Such a crate is never taken from crates.io and never vendored here.
`LibraryChecker revendor animation` (MAINTAINER-README.txt, THE MAINTAINER TOOL,
has every step) does it:
 1. Re-vendor the WebGpu set first when it changed (`LibraryChecker revendor`
    with no package name does webgpu, graphics and animation in that order),
    so that this set's masters are the WebGpu package's crates as they will
    ship.
 2. `LibraryChecker revendor --plan animation`: from the current lock, which
    crates come from the platform, which from the WebGpu package and which
    from crates.io (only those this package adds). It runs and changes
    nothing.
 3. `LibraryChecker revendor animation`: in scratch folders outside the
    repository the masters are unpacked and patched into a copy of
    ../../animation-crates by path, seeded with the set's current Cargo.lock
    (so that nothing else moves; `--update` resolves the crates no master
    provides fresh); cargo resolves against the crates.io index - and stops,
    before anything is downloaded, if a requirement would need a version of a
    master crate its master does not carry; `cargo vendor` downloads only the
    crates no master provides; a second, offline resolve from the masters and
    the downloaded crates writes the lock. ../../vendor is brought in step -
    ONLY the crates no master provides (a folder already identical is left
    untouched; a crate that an upstream package now provides is removed) - and
    ../../animation-crates/Cargo.lock is rewritten only when it changed.
 4. Read the licence files of every crate that is new to the set.
 5. Run the gate and regenerate the notices (`LibraryChecker notices
    --write`), read the difference, and run the Animation tests (their real
    Materialize resolves and checks the crate offline and runs its unit
    tests).

A CRATE THAT MOVES UPSTREAM (the WebGpu package or the platform starts to
provide a crate this set vendors): re-vendor the upstream set first, then
this one; the crate leaves ../../vendor and this set takes it from its
master. (Before 2026-11-28 the set was taken with a resolve seeded with the
platform's and the WebGpu set's locks and `cargo vendor` from crates.io; the
master-copy revendor then re-took it and left every folder byte for byte as
it was.)

If a requirement of a new kurbo or peniko cannot be met by the version the
platform or the WebGpu package carries - step 3 stops - do not vendor: the
upgrade waits for a platform release (or a WebGpu crate set) that satisfies
it, or the owner decides otherwise.

WHAT MUST MOVE TOGETHER
-----------------------
  - THE PLATFORM AND THE WebGpu CRATE SET. Every republish of the platform
    (and every change of the WebGpu crate set) means: re-vendor this crate
    set from its masters as above (after the WebGpu set), run the gate.
  - kurbo and peniko are released by the same project; peniko re-exports
    kurbo (and the `color` crate), so take versions that agree (peniko's
    dependency decides kurbo's version).
  - The first-party crate codebrix-webgpu-animation names both at exact
    versions: move them with the crate set, change the crate's own version,
    and run its unit tests and the GraphicsDemo "animation" application in a
    browser.
  - The renderer takes code from vello (the blend and compose shader code,
    the gradient and ramp code; see the package's notices header). vello is
    NOT a dependency and nothing waits for its releases; refresh that code
    only on purpose, as MAINTAINER-README.txt (THE ANIMATION CRATE) says.

THINGS TO WATCH
---------------
  - kurbo's src/cubicbez.rs names three functions as a port of fontTools'
    cu2qu; the notices header credits it.
  - color carries a generator script of its own (make_x11_colors.py); it is
    part of the crate as published and is never run.
  - euclid is named in the lock through kurbo's weak `euclid?/std` feature
    although it is not compiled in; it is the platform's.

================================================================================
UPGRADE NOTES: colorous (the perceptual colour maps in the Plotter package's
crate set)
================================================================================

Read the generic procedure in the MAINTAINER-README.txt at the repository root
(VENDORED SNAPSHOTS) first. This file holds what is particular to this crate.

WHERE IT COMES FROM
-------------------
  colorous 1.0.16   https://crates.io/crates/colorous/1.0.16  (professional
                    colour schemes ported from d3-scale-chromatic, from
                    https://github.com/dtolnay/colorous) - "Apache-2.0",
                    David Tolnay (its LICENSE-APACHE), with a NOTICE file.
                    sha256:e4e18bf7a165bf7028fde98609a0f1e8f7498d762a212598e6c891f6893556ec

(The checksum is that of the .crate file crates.io serves, as cargo records it
in the folder's .cargo-checksum.json "package" field and in the crate set's
Cargo.lock.) The licence file and the NOTICE file were read in the vendored
copy before the crate came in: LICENSE-APACHE is the plain Apache License 2.0
text; NOTICE carries two upstream notices - d3-scale-chromatic (BSD-3-Clause,
Copyright 2010-2018 Mike Bostock) and ColorBrewer (Apache-2.0, Copyright (c)
2002 Cynthia Brewer, Mark Harrower, and The Pennsylvania State University).
Both families are on the allowlist, and the generated notices reproduce the
NOTICE file in full (the Apache License, Section 4(d)). The crate is in
../../vendor exactly as crates.io published it (`cargo vendor --versioned-dirs`
form), never patched. NO UPSTREAM PACKAGE PROVIDES IT - not the platform, the
WebGpu or the Animation package - so it is THIS PACKAGE'S OWN crate, the only
crate of the set a revendor fetches from crates.io (`LibraryChecker revendor
--plan` lists exactly this one under "from crates.io"). It was approved by the
owner by name, at 1.0.16; a newer version is a new approval. It came in
with `LibraryChecker revendor plotter`.

WHAT IS PINNED
--------------
../../plotter-crates/Cargo.toml names `colorous` exactly ("=1.0.16"), for
every target, with its DEFAULT FEATURE `std` (its only feature). It has no
dependencies, so it brings no other crate; its dev-dependencies (for its own
examples and tests) are not in the lock and not vendored. codebrix-plotter
names it at the same version with the same feature. It declares rust-version
1.60.

WHAT IT GIVES THE PLOTTER
-------------------------
The perceptual colour maps of the plot palettes: Viridis, Inferno, Magma and
Plasma as SAMPLED TABLES evaluated through a spline, and Cividis (and Turbo)
as FITTED CURVES - so Cividis can differ slightly from a table-based
implementation of it, a difference judged by eye only. It also carries Warm,
Cool, Cubehelix, Rainbow, Sinebow and the ColorBrewer sequential, diverging
and categorical sets. The simple maps (Jet, Hot, Cool, Gray, Hue, Rainbow,
BlueWhiteRed, BlackWhiteRed) are written in codebrix-plotter itself from their
definitions, not taken from here.

THINGS TO WATCH
---------------
  - The crate carries GitHub files of its own project (.github/FUNDING.yml and
    .github/workflows/ci.yml), an example and tests, and a Cargo.lock of its
    own. Part of the crate as published, never compiled into anything of ours
    and never run; the gate's workflow check lists the crate in a note.
  - On an upgrade (a new version is a new approval): read LICENSE-APACHE and
    NOTICE again; check that the five perceptual maps are still there under
    the same names; re-run the crate's palette tests; regenerate the notices
    (`LibraryChecker notices --write`) and read the difference.

================================================================================
END OF UPGRADE NOTES
================================================================================

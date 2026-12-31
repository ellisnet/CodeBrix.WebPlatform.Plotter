================================================================================
MAINTAINER-README: CodeBrix.WebPlatform.Plotter
Notes for people and agents MAINTAINING this repository - not for package
consumers
================================================================================

If you are CONSUMING the NuGet package, stop reading and open AGENT-README.txt
instead. Everything below is about the repository itself: how it is laid out,
how it builds, how it is tested, how it is packaged, and the conventions the
source follows.


PURPOSE AND SCOPE
=================
This repository produces one NuGet package, which brings a crate bundle to a
CodeBrix.WebPlatform frontend:

    PackageId:  CodeBrix.WebPlatform.Plotter.ApacheLicenseForever
    Assembly:   CodeBrix.WebPlatform.Plotter
    Project:    src/CodeBrix.WebPlatform.Plotter/CodeBrix.WebPlatform.Plotter.csproj
    Carries:    the first-party crate codebrix-plotter and the third-party
                crates only it needs (colorous), in one archive, and their
                generated notices; PlotterCrates.Register() registers them
                after the bundles they build on.
    Depends on: Core, WebGpu.Animation (exact pins)
    License:    Apache-2.0
    Consumer documentation: AGENT-README.txt (repo root)

A FRONTEND-FUNCTIONALITY-ONLY LIBRARY: nothing of it runs on a backend, and no
other package of the family knows about plots. The repository follows the
model of CodeBrix.WebPlatform.Audio and CodeBrix.WebPlatform.GameEngine (a
crate-carrying package with its maintainer tool) and of the Animation package
of CodeBrix.WebPlatform.WebGpu (a package whose bundle holds only what it adds
to another package's bundle); those repositories' MAINTAINER-README.txt files
are the fuller account of the shared machinery. What is particular to this
repository is written here.


THE RULES OF THE PACKAGE
========================
  - EXACT PINS, ONE CORE. Every reference the packed project makes to another
    CodeBrix.WebPlatform package is exact (Version="[x.y.z.w]"), and the
    versions are written in ONE place, FamilyVersions.props (THE FAMILY'S
    PACKAGES). The Animation pin is an exact pin ACROSS REPOSITORIES: this
    package is rebuilt and republished whenever the WebGpu family is. THE
    ONE-CORE RULE: the WebGpu family release used here pins the same Core, the
    Core this repository pins (LibraryChecker, group "platform", checks it from
    the referenced assemblies).
  - NO ASP.NET IN src/ OR libs/: no Microsoft.AspNetCore.App framework
    reference, no Web SDK, no Microsoft.AspNetCore.* package (LibraryChecker,
    group "no-aspnet"; the package-contents tests check the project file, the
    built assembly's references and the packed nuspec). Tests and samples may
    use ASP.NET for their backends.
  - THE DEPENDENCY RULES (LibraryChecker, group "family"): the library
    references Core and WebGpu.Animation only, and no project; the
    first-party crate names, of the codebrix-* crates, only
    codebrix-webgpu-animation, codebrix-webgpu (through which the Animation
    crate is built) and the platform's types crate.
  - THE MASTER-COPY RULE: a crate a package upstream of this one provides is
    always that package's copy, never taken from crates.io (VENDORED
    SNAPSHOTS). The chain: Plotter -> WebGpu.Animation -> WebGpu -> the
    platform.
  - LICENCE RULE. Everything a developer clones from this repository is
    available under Apache-2.0 or a more permissive licence. The allowlist in
    tools/licensing/license-allowlist.json is the owner's file: only he edits
    it.
  - NOTHING IS DOWNLOADED at build or test time (NuGet restore excepted). No
    Node.js, no JavaScript of ours, no shell scripts, no GitHub workflow
    files, no nuget.config and no feed folder in the repository.


REPOSITORY LAYOUT
=================
    src/CodeBrix.WebPlatform.Plotter/        the library (packable)
      PlotterCrates.cs                       the registration call, the paths,
                                             the notices, the identity
      PlotterRustCrate.cs                    the crate's names
      InternalsVisibleTo.cs                  the grant to the test project
      FamilyVersions.props                   the versions of the other
                                             CodeBrix.WebPlatform packages
                                             (imported; never packed)
      PlotterCratesArchive.targets           the archive writer (an inline
                                             MSBuild task; never packed)
      buildTransitive/CodeBrix.WebPlatform.Plotter.ApacheLicenseForever.targets
                                             copies plotter-crates/ beside a
                                             consuming program
      Rust/plotter-crates/                   THE CRATE SET (Cargo.toml, its
                                             Cargo.lock, an empty src/lib.rs,
                                             .cargo/config.toml pointing cargo
                                             at ../vendor, offline)
      Rust/vendor/                           the vendored crates: only those no
                                             upstream package provides
      Rust/codebrix-plotter/                 THE FIRST-PARTY CRATE
      Rust/vendoring/<library>/              UPGRADE-README.txt per library
      Rust/notices/                          notices-header-PlotterCrates.txt
                                             (hand-written) and
                                             THIRD-PARTY-NOTICES-PlotterCrates.txt
                                             (generated)

    libs/CodeBrix.WebPlatform.Plotter.LibraryChecker/
                                             the maintainer tool (THE
                                             MAINTAINER TOOL). Not packable.

    tests/CodeBrix.WebPlatform.Plotter.Tests/
                                             the library's tests: the
                                             registration, the archive, what the
                                             package carries, and the
                                             real-materialize tests (Materialize/);
                                             Fonts/ holds the test font with its
                                             licence file
    tests/CodeBrix.WebPlatform.Plotter.Tests.SampleBackend/
                                             the fixture backend the materialize
                                             tests read (never run)
    tests/CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests/
                                             the maintainer tool's tests

    tools/licensing/license-allowlist.json   the approved licences (the
                                             owner's file)

    samples/PlotterDemo/                     the sample (its own solution,
                                             PlotterDemo.slnx, outside the root
                                             solution; its own MAINTAINER-README
                                             and THIRD-PARTY-NOTICES); takes the
                                             package by exact version

    CodeBrix.WebPlatform.Plotter.slnx        the solution: the library, the
                                             maintainer tool and, in the Tests
                                             folder, every test project and the
                                             fixture backend; its Solution Items
                                             folder carries .gitignore,
                                             AGENT-README.txt, EXTRAS-README.txt,
                                             global.json, icon-codebrix-128.png,
                                             LICENSE, MAINTAINER-README.txt,
                                             README-INDEX.txt, README.md and
                                             THIRD-PARTY-NOTICES.txt

    global.json                              pins the .NET SDK (the family's
                                             file for this repository family)
                                             and selects the
                                             Microsoft.Testing.Platform test
                                             runner

    .gitattributes, .gitignore               LF line endings everywhere; binary
                                             files declared binary; see GIT AND
                                             THE VENDORED FOLDERS

    AGENTS.md, CLAUDE.md, .clinerules, .cursorrules,
    .cursor/rules/agent-readme.mdc, .windsurfrules,
    .github/copilot-instructions.md, .junie/guidelines.md
                                             the AI-agent pointer stubs; all
                                             point at README-INDEX.txt


BUILDING
========
    dotnet restore CodeBrix.WebPlatform.Plotter.slnx
    dotnet build   CodeBrix.WebPlatform.Plotter.slnx
    dotnet build   --configuration Release CodeBrix.WebPlatform.Plotter.slnx

Every family package the repository pins is published, from nuget.org. A
family release that is not yet on nuget.org is restored from a local folder of
its packages, named on the command line (never in the repository):

    dotnet build CodeBrix.WebPlatform.Plotter.slnx -p:RestoreAdditionalProjectSources=<folder>

The build must report 0 warnings and 0 errors. Target framework: net10.0 only;
never retarget. global.json pins the SDK the CodeBrix.WebPlatform family
builds with; keep it as it is unless the whole family moves together.
GenerateDocumentationFile is ON: fix CS1591 at the source, never NoWarn.

THE CRATE ARCHIVE. The library writes its archive with the task of
PlotterCratesArchive.targets: obj/plotter-crates/plotter-crates.zip. It holds
the name-version folders at its top and nothing else: every vendored crate
byte for byte, and the first-party crate in VENDORED FORM (folder
<name>-<version> from its Cargo.toml, its files except target/, .cargo/ and
Cargo.lock, and a GENERATED .cargo-checksum.json with "package":null). THE
ARCHIVE IS DETERMINISTIC: ordinal path order, one fixed time stamp, no file
permissions. It is written incrementally: only when a file of the vendor
folder or the first-party crate, the crate set's lock, the project file or the
task's file is newer than the archive. The archive and its generated notices
are packed under tools/plotter-crates/ and copied to the output folder (for
project references) and, in a consuming project, by the package's
buildTransitive targets with CopyToOutputDirectory IfDifferent - not
PreserveNewest, which would keep the newer archive of a later package when a
program moves to an OLDER version. The folder name plotter-crates/ is a
contract. EVERYTHING IN THE CRATE FOLDER GOES INTO THE ARCHIVE: never put a
font, a picture or another test asset there.

A CHANGED CRATE AT AN UNCHANGED VERSION IS NOT RECOMPILED by a frontend's cargo
target folder that already built it (every archive entry has the same time
stamp, and cargo takes a vendored name and version as fixed): raise the
crate's version, or delete its compiled files from the frontend's target
folder.

`dotnet build` compiles no Rust: the library project excludes Rust/ from its
items. The crate is built with cargo, OFFLINE, against a MATERIALIZED FRONTEND
(the real-materialize tests do it on every run, TESTING), because it names
crates that come from other packages' bundles and the platform's patch table:
codebrix-webgpu-animation, codebrix-webgpu and the platform's types crate, png
and time, and dioxus, web-sys, js-sys, wasm-bindgen and wasm-bindgen-futures,
so cargo cannot even RESOLVE it from this repository alone. By hand, take a
frontend materialized by the FrontendBuilder of the Core pin with this
package's bundle registered (PlotterCrates.Register() from this repository's
build, which registers the WebGpu and Animation bundles first), so that its
platform/vendor holds every crate the Plotter names (the crate itself is built
from this repository's folder), and point cargo at it on the command line,
from the repository root (nothing is written into the repository but the
crate's git-ignored Cargo.lock):

    F=<that frontend's folder>
    C=(--config "source.crates-io.replace-with=\"v\"" --config "source.v.directory=\"$F/platform/vendor\"" --config "patch.crates-io.codebrix-webplatform-types.path=\"$F/platform/codebrix-webplatform/types\"")
    M=src/CodeBrix.WebPlatform.Plotter/Rust/codebrix-plotter/Cargo.toml
    CARGO_TARGET_DIR=<a folder outside the repository> cargo test --offline "${C[@]}" --manifest-path $M
    CARGO_TARGET_DIR=... cargo build --offline "${C[@]}" --manifest-path $M --target wasm32-unknown-unknown
    CARGO_TARGET_DIR=... cargo clippy "${C[@]}" --offline --manifest-path $M --target wasm32-unknown-unknown
    CARGO_TARGET_DIR=... cargo clippy "${C[@]}" --offline --manifest-path $M --all-targets

(`cargo clippy` takes the --config switches AFTER the word clippy.) Each must
report no warning; cargo's manifest lint unused_dependencies counts. A
frontend's folder only needs materializing again when the crate set, a family
version or the crate's own dependencies change: the crate's source is read
from this repository. THE HOST BUILD (cargo test) compiles the WHOLE crate,
src/browser/ included, with every dependency (none is for one target only): an
application whose pages are prepared as HTML when it is built is compiled for
the machine that prepares them, and a name that is missing there keeps all of
its pages from being prepared (THE FIRST-PARTY CRATE, OUTSIDE A BROWSER). The
Animation crate's text measuring (FontRegistry, measure_text) runs on the
host; a Materialize test proves it with the test font. A test of the crate
that needs a font reads tests/CodeBrix.WebPlatform.Plotter.Tests/
Fonts/ by a path relative to CARGO_MANIFEST_DIR at run time and skips when the
file is not there (a vendored copy of the crate has no repository around it).

Use a target folder of its own for each crate copy you build: two copies of a
crate of one name and version in one target folder make cargo reuse the
wrong test binary.


TESTING
=======
    dotnet test --solution CodeBrix.WebPlatform.Plotter.slnx

or one project:

    dotnet test --project tests/CodeBrix.WebPlatform.Plotter.Tests/CodeBrix.WebPlatform.Plotter.Tests.csproj

THE TEST RUNNER IS Microsoft.Testing.Platform (MTP), selected by the "test"
section of global.json. Keep it - without it `dotnet test` falls back to the
VSTest bridge, which xUnit v3 no longer supports on the .NET 10 SDK. If
`dotnet test --solution` reports that zero tests ran, run a test assembly
directly (dotnet tests/<project>/bin/Debug/net10.0/<project>.dll) and read its
counts. The test projects are xUnit v3 (xunit.v3, xunit.runner.visualstudio
and Microsoft.NET.Test.Sdk) with SilverAssertions. No coverage collector is
referenced. No network is needed. The materialize tests write a frontend and
cargo target folders into the temporary folder (TMPDIR) and delete them.

Plotter.Tests: the registration (the Plotter bundle after the WebGpu and
Animation bundles; again changes nothing), the identity against the project
file and the crate's Cargo.toml, the paths, the messages for a missing archive
and missing notices, the archive (only name-version folders; the vendor folder
byte for byte plus codebrix-plotter and nothing else; the generated checksum
file; path order and one time stamp; no crate an upstream package provides),
what the package carries (PackageContentsChecks.cs: the documents, the archive
and notices, the buildTransitive targets with IfDifferent, the exact pins of
the two dependencies and nothing else, no project reference, no ASP.NET in the
project file or among the assembly's references - and the newest built
.nupkg, opened: its entries, its two exact dependencies, the Animation pin the
version this build was built against, and no framework reference and nothing
of ASP.NET in it).

THE REAL-MATERIALIZE TESTS (Plotter.Tests, Materialize/) run the platform's own
PlatformFrontend.MaterializeAsync with PlotterCrates.Register() called,
against the REAL platform archive, the REAL WebGpu and Animation archives and
this package's archive, OFFLINE. ONE frontend is materialized in a temporary
folder (its Cargo.toml names the platform's shared crate and codebrix-plotter
at its version; its main.rs is Materialize/frontend-main.rs). The tests check
the reported bundles, the crates the bundle adds (codebrix-plotter and
colorous), the vendor folder, `cargo metadata --offline` (one copy of the
platform's types crate), `cargo check --offline --target
wasm32-unknown-unknown` of the frontend without a warning from the crate, the
same `cargo check` for this machine (what a site with prerendered pages needs:
frontend-main.rs names PlotCanvas and the browser calls and has no
target_arch in it), `cargo test --offline` of the crate's own unit tests on the host from the
materialized vendor folder without a warning, and a small host crate that
registers the test font in the Animation crate's FontRegistry and measures
text beside codebrix-plotter. The cargo tests are skipped, with the reason, on
a machine without cargo or the wasm32 target. A new part of the crate's public
API gets a use in frontend-main.rs.

The LibraryChecker tests run the checks on small made-up trees and the whole
gate against this repository, group by group (they need cargo, offline).


THE MAINTAINER TOOL
===================
libs/CodeBrix.WebPlatform.Plotter.LibraryChecker (assembly LibraryChecker) is
this repository's licence and vendoring gate, on the model of the Audio,
GameEngine and WebGpu repositories' tools. It runs from the repository:

    dotnet run --project libs/CodeBrix.WebPlatform.Plotter.LibraryChecker
    dotnet run --project libs/CodeBrix.WebPlatform.Plotter.LibraryChecker -- <group>
    dotnet run --project libs/CodeBrix.WebPlatform.Plotter.LibraryChecker -- notices --write
    dotnet run --project libs/CodeBrix.WebPlatform.Plotter.LibraryChecker -- revendor --plan
    dotnet run --project libs/CodeBrix.WebPlatform.Plotter.LibraryChecker -- revendor [plotter] [--offline] [--update]

It references FrontendBuilder (the platform's crate archive, its lock and its
shared crate) and the WebGpu and Animation packages, all at the versions of
FamilyVersions.props: their buildTransitive targets copy their crate archives
beside the tool, and those archives are the MASTERS of the crates they
provide. Its check groups:

    no-node      nothing of ours uses Node.js outside samples/ and the
                 vendored crates
    no-aspnet    nothing under src/ or libs/ references ASP.NET (the
                 MSBuild files read: *.csproj, *.props, *.targets)
    vendor       the vendor folder holds exactly the crates of the set's lock
                 no upstream package provides, every file as its checksum file
                 records it, each as crates.io published it; git ignores no
                 vendored file; no GitHub workflow files (those inside a
                 vendored crate are listed in a note)
    platform     THE STRICT RULE for the vendor folder against the platform's
                 archive; the browser binding crates the first-party crate
                 names are the platform's versions; the package project pins
                 Core to the platform version compared against; THE FAMILY
                 PINS: Animation pinned exactly at the version the tool's
                 masters come from, and it and the WebGpu package built
                 against the same Core as ours
    first-party  codebrix-plotter is ours (Apache-2.0, publish = false, a name
                 no other crate has), every dependency at an exact version the
                 vendored crates or the package's masters carry (the masters'
                 archives hold their own first-party crates in vendored form);
                 the platform's shared crates at exactly the version of the
                 referenced FrontendBuilder
    family       THE DEPENDENCY RULES (THE RULES OF THE PACKAGE)
    web-sys      the web-sys features the first-party crate names, and which
                 of them are among the platform's RELEASED web-sys features (the
                 platform's web-sys patch; the clipboard declarations Navigator
                 and Clipboard). A released declaration is used by naming its
                 cargo feature - never --cfg=web_sys_unstable_apis, never a
                 binding of the crate's own
    licenses     the crates compiled into a wasm32 application against the
                 "everywhere" tier, every crate of the set against the
                 vendored tier, the crate folders scanned for undeclared
                 licence files; every vendored crate audited
    notices      the generated notices are the header plus what the audit
                 produces (`notices --write` regenerates them); the header and
                 the generated file state that the first-party crate is ours
                 under Apache-2.0 and name every crate the set chooses by name;
                 the project packs the file beside its archive
    documents    every path README-INDEX.txt lists exists; the root
                 THIRD-PARTY-NOTICES.txt points at the generated notices and
                 names every crate the set chooses by name

Exit code 0 when every check passes, 1 when one fails, 2 for a usage error.
Run it before every commit that touches the crate set, the vendor tree, the
first-party crate's manifest, the notices or FamilyVersions.props.

`revendor` re-takes the vendored crates under THE MASTER-COPY RULE. The
masters, furthest upstream first: the platform -> WebGpu -> Animation. A crate
an upstream package provides is NEVER fetched from crates.io and is not
vendored here; only crates no master provides are fetched (in scratch folders
outside the repository, with a cargo home of their own; a requirement a
master's version does not meet stops the run before anything is downloaded).
--offline runs cargo offline throughout; it is enough while every crate the
set needs is in a master or already in the vendor folder at its locked
version (today colorous is the set's only crate, from crates.io). A vendor
folder already identical to its source is left untouched; a lock is rewritten
only when it differs. `revendor --plan` prints, from the current lock and
without running cargo, where each crate would come from - run it first.

WHEN THE GATE REJECTS A LICENCE: never add a licence to the allowlist (the
owner's file); drop the crate or the feature that brings it, or take it to the
owner.


PACKAGING AND PUBLISHING
========================
GeneratePackageOnBuild is true, so every build emits a fresh .nupkg
(src/CodeBrix.WebPlatform.Plotter/bin/<Configuration>/). Versioning is the
CodeBrix date-stamped scheme, computed in the project from
System.DateTime.UtcNow as 1.<years-since-base>.<day-of-year>.<minute-of-day>
(not SemVer; two builds in one UTC minute give the same version - never
publish two packages from one minute). The registration class reads its
package version from the assembly.

The package ships: its assembly and XML documentation, the icon, README.md,
AGENT-README.txt, THIRD-PARTY-NOTICES.txt, tools/plotter-crates/plotter-crates.zip
and THIRD-PARTY-NOTICES-PlotterCrates.txt, and its buildTransitive targets.
MAINTAINER-README.txt, EXTRAS-README.txt and README-INDEX.txt are repo-only.
Look in the nuspec: two exact dependencies, no frameworkReferences.

A SAMPLE TAKES THE PACKAGE AS A PACKAGE, never as a project reference into
src/: build the library in Release, copy the .nupkg from
src/CodeBrix.WebPlatform.Plotter/bin/Release/ into a local package folder
outside the repository, reference CodeBrix.WebPlatform.Plotter.ApacheLicenseForever
at exactly that version from the sample's build program, and restore with
-p:RestoreAdditionalProjectSources=<that folder> (and the folder of any
unpublished family package). A sample that takes a new package at an
UNCHANGED crate version deletes its frontend's cached build of the crate
(frontend/target/**/build/codebrix-plotter*) first.

Never publish a package built without its crates or its generated notices:
run the gate first and look inside the .nupkg. Publish after the family
packages it pins are on nuget.org. Jeremy publishes the packages; agents never
publish.


THE FAMILY'S PACKAGES
=====================
The other CodeBrix.WebPlatform packages are referenced as NuGet packages,
never as projects of another repository. Their versions are written ONLY in
src/CodeBrix.WebPlatform.Plotter/FamilyVersions.props:
  CodeBrixWebPlatformVersion        the platform's packages (the Core pin of
                                    the library; the FrontendBuilder
                                    references of the maintainer tool and the
                                    tests)
  CodeBrixWebPlatformWebGpuVersion  WebGpu.Animation (the library's pin), and
                                    the maintainer tool's WebGpu and Animation
                                    references
Every project that references one imports the file. There is no nuget.config
in the repository: a release not yet on nuget.org is restored from a local
folder passed to the restore (BUILDING), and the versions move to the
published ones before this package is published.

WHEN A FAMILY PACKAGE IS REPUBLISHED: set the new version(s) in
FamilyVersions.props (the WebGpu family release must pin the same Core as
CodeBrixWebPlatformVersion), restore, run `LibraryChecker revendor --plan`,
then `LibraryChecker revendor`, move the exact versions in codebrix-plotter's
Cargo.toml where it names crates of those packages (the first-party group
says which), raise the crate's version, run the gate (`notices --write` if
the vendor folder changed) and the tests, then republish the package.

WHEN THE FIRST-PARTY CRATE NAMES A CRATE OF A PACKAGE IT DEPENDS ON
(codebrix-webgpu-animation, codebrix-webgpu, the platform's
codebrix-webplatform-types) or a third-party crate one of them carries (png,
time, dioxus, the binding crates): name it in the crate's own Cargo.toml at
EXACTLY the version the master archive carries (the first-party group says
which), never in the crate set. A third-party crate no upstream package
provides is a new crate: the owner approves it first; it goes into the crate
set; then revendor, regenerate the notices, give the materialize test
frontend a use of the new API, run the gate and the tests.


CODING CONVENTIONS
==================
  - Nullable reference types are OFF. Never use '?' on reference types and
    never the null-forgiveness '!' operator. Value-type nullables are fine.
  - No <ImplicitUsings> and no global usings: every file lists its own using
    directives at the top, System.* first, alphabetical within each group.
  - File-scoped namespaces only. No fabricated banner comments.
  - XML doc comments on every public member; CS1591 is fixed at the source.
  - InternalsVisibleTo grants live in InternalsVisibleTo.cs at the project
    root, never in the csproj.
  - Tests: xUnit v3 with SilverAssertions' fluent form; files named
    <ClassUnderTest>Tests.cs (descriptive names for files that check several
    things, such as PackageContentsChecks.cs, and for helpers); methods
    MemberName_snake_case_description or plain snake_case; //Arrange //Act
    //Assert in multi-statement tests, expression bodies for single
    statements; every cancellable call gets TestContext.Current.CancellationToken.
  - The library project carries the canonical date-stamped version block.
  - Rust: doc comments (///) on everything public; source organised in folders
    by subject; files of a readable size; no warnings on the host or wasm32
    (clippy included); no `unsafe` without a written reason.


VENDORED SNAPSHOTS
==================
The vendor folder holds point-in-time snapshots of crates (`cargo vendor
--versioned-dirs` form, each folder with its .cargo-checksum.json). They are
never edited: cargo records a checksum for every file and refuses to build
from a crate whose files no longer match. What we know about them lives in
Rust/vendoring/<library>/UPGRADE-README.txt.

THE MASTER-COPY RULE (for every CodeBrix.WebPlatform.* repository): if package
C depends on package B, B's crates are the master copies of those crates for
C; if B depends on package A, A's copy of a crate A provides is the master for
B and for C. So a crate's master is the copy of the FURTHEST-UPSTREAM package
that provides its name. A crate an upstream package provides is NEVER taken
from crates.io, here or by a revendor, and the gate checks it against its
master, not against crates.io. The Plotter package holds only what no upstream
package provides: its bundle adds to the Animation package's.

THE CRATE SET decides the crates. Rust/plotter-crates/Cargo.toml names
colorous (the perceptual colour maps; THIS PACKAGE'S OWN, from crates.io,
approved by the owner by name; vendoring/colorous/UPGRADE-README.txt), the
only crate no upstream package provides. The crates the Plotter takes from the
Animation, WebGpu and platform packages are not in the set: they reach a
frontend through those packages' bundles. A crate set NEVER names a
first-party crate (codebrix-*). Adding a crate or a feature that brings one is
a new crate set: the owner approves it first, and the licence files inside
every new crate are READ before it comes in.


THE FIRST-PARTY CRATE
=====================
Rust/codebrix-plotter is written here: Apache-2.0 under the repository's
LICENSE, publish = false, every dependency at an exact version the package's
vendored crates or masters carry. Change `version` in its Cargo.toml whenever
its content changes in a package that ships. It keeps a browser-free core
(plain Rust), a rendering module and a browser module, all three built and
tested on the host as well as built for wasm32. NO FETCHING AND NO STORAGE:
the crate never talks to the network and keeps no settings; the application
hands it data and font bytes.

OUTSIDE A BROWSER. The browser module is ONE CODE for every target: no
target_arch gate on a module, a public name or a dependency, and no second
implementation for the host. web-sys, js-sys and wasm-bindgen compile
everywhere, but a call into them outside a browser panics. What keeps such a
call from being reached:
  - PlotCanvas draws a WebGpuBoundary (codebrix-webgpu), whose request is
    never answered there, so PlotCanvasOnGpu inside it is never made: nothing
    in it needs a guard. It draws the boundary's waiting state: the `pending`
    element, or nothing. In the browser the boundary asks only once the
    application is attached to its page, so both draw the same page.
  - browser/web.rs window() is the one way to the page's window. It is None
    outside a browser, and every caller then does what it does in a page
    without one: offer_download returns its error, a clipboard text is refused
    and the reason kept, the cursor and the size are not set, the
    reduced-motion query is absent. console_warn writes nothing there.
  A new browser call starts from web::window(); a new hook or constructor an
  application calls while a page is first drawn asks the browser nothing (or
  waits for codebrix_webplatform_types::attach::attached()). `pending` is taken
  out of the properties before they go to PlotCanvasOnGpu: an element is equal
  only to itself, and the canvas would be drawn again with every draw of the
  page around it. Neither PlotCanvas nor the boundary writes an inline style
  (a prepared page is read under a Content-Security-Policy that refuses one);
  the canvas gets its size through its style object, once it is there.
  The tests: browser/tests_outside_a_browser.rs, with browser/test_page.rs (a
  page drawn on the host and written as HTML; test code only).

THE RULE OF ITS WRITING: the crate has the names, concepts and observed
behaviour of the .NET library CodeBrix.Plotter, and NO CODE of it. It is written
from that library's DOCUMENTED behaviour and from OBSERVING its published NuGet
package through its public API (THE OBSERVED-.NET TEST TABLES); the .NET
library's source files are never opened, translated or decompiled. Where its
observed behaviour is a defect for a reader of the plot, or does not fit a
real-time browser library, the crate does what is best for itself and the
difference goes into AGENT-README.txt (DELIBERATE DIFFERENCES FROM THE .NET
LIBRARY) and into the doc comment of the item concerned.


THE CRATE'S LAYOUT
==================
Rust/codebrix-plotter/src/, in folders by subject (never a flat pile; split a
file well before 1500 lines). The modules follow the .NET namespaces:

    lib.rs           crate docs, module list, the root re-exports
    foundation/      value types (DataPoint, ScreenPoint, PlotterRect,
                     PlotterSize, PlotterThickness, PlotLength, DataRange), the
                     small enums (alignments, EdgeRenderingMode, PlotType,
                     SelectionMode, CursorType), FontWeights      (crate root)
    graphics/        PlotterColor, PlotterColors, PlotterPalette(s), PlotterPen,
                     LineStyle, LineJoin, MarkerType, PlotterImage (crate root)
    model/           PlotModel (members; update; layout; render; interaction;
                     polar defaults), ElementCollection, PlotElementCommon and
                     selection, PlotContext, hit-test types, TrackerHitResult,
                     PlotterError                                  (crate root)
    axes/            the Axis trait, AxisCommon, every axis type, the colour
                     axes, `defaults` (the default bodies for axes of an
                     application's own), polar/ (angle and magnitude axes)
    series/          the Series trait, SeriesCommon, the line series, area,
                     scatter, pie, splines, decimator, `tracking` (public helpers
                     for custom series); line/ (the rest of the line family),
                     bar/ (the bar family and the shared bar layout),
                     statistical/, grid/ (heat map, contour, rectangle, vector),
                     financial/
    annotations/     the Annotation trait, AnnotationCommon, the family bases
                     (textual, path, shape) and every annotation type
    legends/         the LegendBase trait, LegendBaseCommon, Legend and its layout
    rendering/       the RenderContext trait, the recording context, the WebGPU
                     context (webgpu_*), FontTextMeasurer, `clipping`, markers,
                     math text, the hand-drawn decorator, png/ (the PNG output and
                     its readback), svg/ (the SVG writer and exporter)
    utilities/       the .NET format-string translators (numbers, dates, time
                     spans, composite formats), date conversions, ValueGrid,
                     contours, FractionHelper, the helper utilities
    input/           event arguments, gestures, keys          (crate root)
    controller/      PlotController, the binding tables, PlotCommands, commands,
                     manipulators/, PlotView, SharedPlotModel (crate root)
    animation/       the opt-in plot animation (eased views, data transitions,
                     entrance effects)
    browser/         PlotLayer, its input translation and view, the overlay
                     looks, export helpers, PlotCanvas, the browser calls
                     (web.rs) and downloads

Every module builds on every target and is tested on the host. Tests are `tests*.rs` files inside the module folder, named in the
folder's mod.rs with `#[cfg(test)] mod tests_x;`.


THE CRATE'S DESIGN RULES (binding on every change)
==================================================
  - NAMES: C# type names kept; members snake_case; overloads get suffixed
    names (pan / pan_points, zoom / zoom_range, transform / transform_xy); enum
    names and members kept, discriminants the C# values where C# gives them;
    C# static classes are unit structs, their properties functions
    (PlotterPalettes::hot64()). A C# null string is an EMPTY String; NaN keeps
    its C# meaning (automatic ends, steps and font sizes; undefined points).
  - INHERITANCE: one trait per family (Axis, Series, Annotation, LegendBase)
    plus a common struct each element holds as a named field and DEREFS to
    (axis: AxisCommon, series: SeriesCommon, annotation: AnnotationCommon,
    legend: LegendBaseCommon; each derefs to PlotElementCommon). A C# class
    derived from a concrete class holds it and derefs to it (TwoColorLineSeries
    holds line: LineSeries). The XY members live in SeriesCommon for every
    series (a non-XY series answers is_xy_series() false). Every trait requires
    common, common_mut, as_any, as_any_mut (no blanket Any impl: it would
    downcast the Box); each has downcast_ref / downcast_mut on the dyn type, an
    IntoElement impl and an ElementDowncast impl.
  - COMPUTED VALUES live in a `pub computed: XComputed` field whose fields are
    pub(crate), read through getters on the common struct; buffers kept between
    frames go there too. Add a `set_*` on the common struct when a custom
    element must set a computed value. Every type has Default with the OBSERVED
    C# defaults and a short constructor.
  - THE TRAITS ARE SHARED GROUND: add to them (a method with a default body, a
    field with a default), never change or remove what others build on.
  - CLOSURES are Rc<dyn Fn ...> in an Option; no Send or Sync. Elements derive
    Clone; Debug by hand where closures are held.
  - ERRORS: where C# throws, Result<_, PlotterError> with a message that says
    what to do; where C# captures during update / render, the model records it
    (get_last_plot_error). NEVER PANIC on data (a wasm32 panic aborts the page);
    no `unsafe`.
  - THE ONE SEQUENCE (model/plot_model_update.rs, _layout.rs, _render.rs):
    update = series' data, default axes, key resolution, extents, the bar
    layout, the axis-range contract (a series widens its axes ONLY in
    update_axis_max_min, through AxisRangeSink, with values each axis accepts),
    actual ranges, format checks, default colours; layout = padding, title,
    the margins loop (at most 10 passes; legend reservations inside it), the
    final transforms; render = the .NET draw order, call for call (annotations
    by layer, axes in a minor then a major pass, series each in its clip with
    equal consecutive clips sharing one push / pop, title, border, legends).
    Change it only with an observed .NET record that shows the change.
  - RenderContext mirrors IRenderContext (order and arguments); dash arrays in
    multiples of the thickness; axes pass PreferSharpness for Automatic,
    series pass their own mode on. FontTextMeasurer (the same FontRegistry as
    the drawing) is what the WebGPU context measures with.
  - TEXT ON THE SCREEN AND IN PNG FILES is the Animation crate's COVERAGE TEXT
    by default (WebGpuRenderContext::set_text_rendering; PlotLayer, PlotCanvas
    and PngExporter carry the one setting). The context hands every text over
    with CoverageBackground::Auto and never a colour of its own (on a
    transparent canvas the browser blends the layer over the page itself; a
    page colour would correct the text twice). The renderer decides: the
    topmost earlier solid fill at least 90 % opaque that HOLDS the text
    (crossing draws - outlines, gridlines, series lines - passed over); with
    something under the text but no such fill, the tint; with nothing under
    it, the renderer's TEXT BACKDROP.
    So: both of PlotLayer's renderers are given
    TextBackdrop::of_canvas_frame(frame) every frame; the PNG exporter gives
    its renderer TextBackdrop::Color(background) for an opaque export
    background (its texture is cleared outside the renderer) and
    TextBackdrop::Page for a see-through one; the plot layer fills the
    model's background into its scene. TextRendering::Outlines is the earlier
    path, kept exactly (one filled outline per text). The host sees only the
    scene: VectorScene::coverage_runs() (each run's transform, glyphs and
    REQUESTED background), and the test-only
    rendering/webgpu_text_background.rs mirrors Auto's search over the draws
    the context made (which texts lie on a box or background of the plot's
    own, which take the tint or the backdrop); the renderer's own counts (coverage glyphs, fallbacks,
    rasterised glyphs, uploads) exist only in a browser - the sample's
    self-test group "text" reads them, and the page-level check there reads
    the composited page.
  - THE CLIPPING RULE FOR NEW SERIES AND ANNOTATIONS: the WebGPU context strokes,
    dashes and fills on the CPU, so geometry far outside the view costs work in
    proportion to its whole length. model.render draws everything through a
    ClippingRenderContext (geometry inside is handed on unchanged, so the
    observed draw records stay identical). An element that GENERATES points
    (splines, sampled functions, arcs, labels per cell) must bound that work to
    what can be seen: create_spline_screen_in with the visible rectangle,
    LineBuffers::set_visible before process_run, counted loops (never `while a
    < end { a += step }` without an integer bound), labels only for what is in
    view; an element that draws outside model.render calls
    clipping::draw_line_clipped / draw_polygon_clipped itself. Keep the buffers
    (ClipBuffers) in computed: nothing allocated per frame. A DECORATOR (a
    context wrapper) sees rectangles and ellipses unclipped and runs inside the
    model's clipping context: one that generates geometry keeps its own clip
    stack (push_clip / pop_clip pass through it), cuts every shape to the
    inflated clip before it generates anything, and caps what one shape and one
    frame (up to clean_up) may cost - as the hand-drawn decorator does
    (XkcdRenderingDecorator::MAX_SKETCH_SAMPLES_PER_SHAPE / _PER_FRAME).
  - PERFORMANCE: no allocation per point in render paths (screen buffers in
    computed, cleared and refilled; slices to the context); cull line-type
    series to the visible x-window by binary search (find_window_start_index,
    defined_extent for undefined heads and tails); axes may allocate a few small
    Vecs and label Strings per layout. An axis that is the base linear axis in
    every per-point member answers Axis::linear_transform (LinearAxis,
    DateTimeAxis, TimeSpanAxis; series/tests_large_data.rs and
    axes/tests_time_fast_path.rs prove the fast path draws the same bits).
  - SHARING WITH THE VIEW: PlotModel is an ordinary owned value (no Rc or
    RefCell inside); SharedPlotModel is the shared handle. The layer runs user
    closures (looks, callbacks, commands) while it holds no borrow of itself; a
    closure that runs inside the model may only reach the model through the
    try_ methods (the panicking borrows say so).
  - EVERY AXIS CHANGE of the controller goes through controller/axis_actions.rs
    (the animation's eased views hook there).
  - THE PLOT ANIMATIONS (animation/): one animation clock per model, moved by
    ONE driving view at a time (animation/clock.rs states the rule); state kept
    by element IDENTITY (animation/identity.rs; index only for an element built
    anew); an exporter or snapshot draws inside model.without_animations (final
    states, the live animation untouched); a tracker or hit test of the
    controller runs with the drawn values (animation/drawn.rs); a transition
    frame allocates nothing in proportion to the data (a series' own values
    into ONE reused buffer through Series::animated_values_into) and runs the
    series' update_max_min once.
  - EVERY PUBLIC ITEM has a doc comment naming the C# member and its default:
    `(C# Foo, default 3)`, and every deliberate difference from .NET.


ADDING AN ELEMENT
=================
AN AXIS: axes/<name>.rs: `pub struct X { pub axis: AxisCommon, ..own members..,
pub computed: XComputed }` with Default (the observed C# defaults: print `new
X()` from the observation program), new(position), Deref / DerefMut to
AxisCommon; impl Axis: the four required members and overrides of what differs
(reuse the free functions of axes::defaults and the axis_* modules); mod.rs:
`mod` + `pub use`; tests: an observed-layout case (ranges, steps, labels,
transform), a pan / zoom table, a draw record.
A SERIES: a file in series/ (a family gets a folder): `pub series:
SeriesCommon`, the C# members with observed defaults, `pub computed`; impl
Series: update_max_min (set_data_extent*), update_axis_max_min when it includes
more than the x / y extents (include_points / include_values - never the raw
extent on an axis that may reject values), set_default_values (from the cycle
only when Automatic), render (transform with transform_xy, break at
!is_valid_value, reuse buffers, obey THE CLIPPING RULE), render_legend,
get_nearest_point (the documented default tracker format), hit_test, selection
through selectable_color; bar-family series implement BarLayoutParticipant.
AN ANNOTATION: a file in annotations/ holding AnnotationCommon or a family base
(path: fill screen_points_mut() then render_path / hit_test_path; shape:
ShapeAnnotationCommon); layer default AboveSeries; tests include clipping by
clip_by_*.
FOR EVERY ELEMENT: observed .NET tables first (below), host tests with the
recording context, a `catalogue_model(id)` builder in the module's
tests_catalogue*.rs for every reference-catalogue model of its group (the
sample's gallery mirrors those), a use in
tests/CodeBrix.WebPlatform.Plotter.Tests/Materialize/frontend-main.rs (the
Materialize test asks every new public API to be named there), a gallery page
or entry in samples/PlotterDemo, and a line in AGENT-README.txt (its area, and
DELIBERATE DIFFERENCES when it has any).


THE OBSERVED-.NET TEST TABLES
=============================
Many tests compare the crate with numbers OBSERVED from the published .NET
package CodeBrix.Plotter.MitLicenseForever: layouts (plot area, axis ranges,
steps, label lists, transforms) to 1e-9, draw records call for call, number and
date formats character for character, tracker texts and hit results. They are
the files named tests_observed_*.rs (with their *_data.rs tables) beside the
modules they test.

THE METHOD (the observation programs are scratch material, kept outside the
repository; nothing in the repository runs or needs them):
  1. A .NET console program references the published
     CodeBrix.Plotter.MitLicenseForever package (and, to draw real pictures,
     the SkiaSharp and HarfBuzzSharp Linux native-asset packages) and builds the
     models through the package's PUBLIC API only - never its source, never a
     decompiler.
  2. It renders each model into a RECORDING IRenderContext of its own that
     prints every call with exact numbers (the "R" round-trip format) and
     measures text as 0.6 x 1.2 of the font size - the rule the crate's
     SimpleTextMeasurer applies, so that layouts compare exactly without fonts
     (a few tables use real Roboto metrics instead).
  3. A small generator turns the printed output into the Rust tables; the
     tests rebuild the same models in Rust, render them into
     RecordingRenderContext and compare. The generator writes a NEUTRAL
     header comment: what the table holds and that it was generated from the
     .NET library's output (the names of the output files may be given) -
     never who made it, when, or a path outside the repository (a test of
     Plotter.Tests, RepositoryTextTests, fails on such history).
To ADD a case: add the model to the observation program, run it, regenerate the
table, add the model's Rust twin to the test. To REGENERATE after a new .NET
package: re-run the program on that package and diff the tables - a change is
either a fix to follow or a new deliberate difference to list.
The tables are inside the crate folder and so travel in the crate archive (they
are compiled only by `cargo test`); whether to keep them in the package is the
owner's decision.

THE REFERENCE PICTURES (for people, not for tests): the same kind of program
draws each model of the reference catalogue into an 800 x 500 PNG with the .NET
library; the sample's gallery can show them beside the live plots (the sample's
MAINTAINER-README). Looks are judged by eye; there is no image-comparison
oracle.


THE FULL GATE
=============
Before a commit that touches the crate (the commands of BUILDING, TESTING and
THE MAINTAINER TOOL; every one with no warning):
  1. cargo test --offline (host) of the crate against a materialized frontend;
  2. cargo build --offline --target wasm32-unknown-unknown;
  3. cargo clippy (wasm32) and cargo clippy --all-targets (host);
  4. dotnet build CodeBrix.WebPlatform.Plotter.slnx (0 warnings, 0 errors);
  5. dotnet test --solution CodeBrix.WebPlatform.Plotter.slnx (the
     real-materialize tests build the crate from the freshly built archive and
     run its host tests without a warning);
  6. dotnet run --project libs/CodeBrix.WebPlatform.Plotter.LibraryChecker (all
     groups);
  7. for a change that shows: the sample built with a new package (THE
     PACKAGES), its tests, and its self-test in a browser with WebGPU
     (samples/PlotterDemo/MAINTAINER-README.txt) - DONE with 0 failed.
Raise the crate's `version` in its Cargo.toml when its content changes in a
package that ships.


MEASURING PERFORMANCE
=====================
The sample's live page (/live) has a BENCHMARK button: 1, 2 and 4 traces at 1e3 to 1e6 points a
trace, the decimator on and off, the whole window or its newest 1 %, each frame drawn OFF-SCREEN
on the page's GPU (no frame cap) and timed part by part (update, scene build, the Animation
renderer's CPU work, submit-to-done latency), medians of warm frames; a configuration slower than
its "unusable" limit ends its series. Run it in a release build, at a known device pixel ratio, on
an idle machine, and compare before / after a change in the same session. The AGENT-README
(LIVE DATA AND PERFORMANCE) quotes the headline rows of the last full table; replace them when the
numbers move, with the conditions they were measured under. The crate's host tests
series/tests_large_data.rs check that the fast paths (linear axes, sorted x) give exactly the
draw calls and ranges of the general ones.


THE PACKAGES
============
Every family package this repository pins (the platform, the WebGpu family)
and the Plotter package the sample takes are published, from nuget.org only:
FamilyVersions.props and the sample's project files name published versions,
and there is no local package feed (no nuget.config, no feed folder and no
RestoreAdditionalProjectSources in any file of the repository). Set a version
only once nuget.org serves it.
A package that is not yet on nuget.org (a new family release, or a new build
of this package checked through the sample) is restored from a LOCAL FOLDER
of packages outside the repository, passed to every restore as
-p:RestoreAdditionalProjectSources=<folder> - never a nuget.config, never a
feed folder in the repository. FamilyVersions.props then names those
unpublished versions, and codebrix-plotter's Cargo.toml the crate versions
their archives carry; keep a list of every such place, and move each to the
published version (and drop the restore switch) before this package is
published.
The sample takes a new build of THIS package the same way: build the library in Release, copy
the newest .nupkg from src/CodeBrix.WebPlatform.Plotter/bin/Release/ into the
local folder, set PlotterPackageVersion in the sample's build program to that
exact version, and (when the crate's version did not change) delete the
crate's cached build below the sample's frontend/target first. A family package
fixed for this repository's sake gets a NEW version in the local folder; a
package already in the folder is never rebuilt under its old version.


NOTICES
=======
THE ROOT THIRD-PARTY-NOTICES.txt is packed into the package, so it is short
and written by hand: what the LICENSE covers, an entry for the vendored crate
that names each crate the crate set chooses by name, with a pointer to the
GENERATED notices, and the test font. Never paste generated text into it (the
gate's documents group checks the pointer and the names).

THE GENERATED FILE (Rust/notices/THIRD-PARTY-NOTICES-PlotterCrates.txt) is the
hand-written header notices-header-PlotterCrates.txt plus what the licence
audit produces (`LibraryChecker notices --write`): Part 1, the crates compiled
into an application that uses the first-party crate, Part 2, the crates
carried but not compiled in, each with its declared licence, the licence used,
source, checksum and licence files, and each distinct licence text - for
colorous its LICENSE-APACHE and its NOTICE file with the d3-scale-chromatic
and ColorBrewer notices. Edit only the header; regenerate after every change
of the header or the vendor folder, and read the difference. It is packed into
the package and handed to applications by ReadNotices().

The root LICENSE covers the code written here. Do not describe the repository
as "Apache-2.0" without that qualification anywhere.


GIT AND THE VENDORED FOLDERS
============================
  - LINE ENDINGS. .gitattributes keeps text files LF everywhere, declares the
    binary types (fonts among them), and marks the vendor tree `-text`, so git
    never touches a byte in it. Font licence files (OFL.txt) are `-text` too:
    they stay byte for byte as the CodeBrix.Platform.Fonts.* repositories hold
    them (the Roboto OFL.txt has CRLF line endings there). A Plotter.Tests test
    checks these rules.
  - IGNORED FILES. The last line of the root .gitignore un-ignores everything
    inside the vendor tree. Keep it LAST. The gate's vendor group asks git and
    fails if any vendored file is ignored.
Never commit: target folders, the first-party crate's Cargo.lock, bin/ and obj/
(the archive is written under obj/). The crate set's Cargo.lock IS committed
(it is the pin), and so is the sample frontend's Cargo.lock (as the sibling
repositories' sample frontends do); the materialized platform/, src/generated/,
assets/generated/, .cargo/ and target/ folders of the sample frontend ignore
themselves.


PROVENANCE AND VENDORED SOURCES
===============================
The assembly contains no third-party source. The repository CARRIES
third-party code outside the assembly: the vendored crate in
src/CodeBrix.WebPlatform.Plotter/Rust/vendor, shipped in the package as an
archive and recorded in the generated notices and the UPGRADE-README.txt file
under Rust/vendoring/; and the test font (tests only, in no package). The
first-party crate, shipped in the same archive, is this repository's own.
THIRD-PARTY-NOTICES.txt is updated whenever any of this changes.

FONTS. The package carries no font, and the library uses only fonts that ship
in a CodeBrix.* NuGet package: the test font is Roboto, taken from the
CodeBrix.Platform.Fonts.Roboto repository. An application chooses its own
fonts and carries them itself; the PlotterDemo sample, an application, carries
Roboto and Open Sans (the fonts of the CodeBrix.Platform.Fonts.Roboto and
CodeBrix.Platform.Fonts.OpenSans packages), each with its licence file.


NOTES
=====
  - LICENSE, .gitignore, .gitattributes and global.json are the family's files
    for this repository family; keep them as they are, apart from the rules
    for the Rust material at the end of .gitignore and .gitattributes.
  - The AI-agent pointer stubs at the repo root are byte-for-byte copies of the
    canonical family versions (the CodeBrix.SkiaSvg repository); they are not
    per-repo content and are never edited here.
  - Everything in the repository uses LF line endings, except the files kept
    byte for byte (the vendor tree, the font licence files).


================================================================================
END OF MAINTAINER-README
================================================================================

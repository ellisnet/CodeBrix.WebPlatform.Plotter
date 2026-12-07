# CodeBrix.WebPlatform.Plotter Blueprints: The application around the plots

These recipes cover the application around the plots, as the PlotterDemo
sample builds it: a sample with its own solution, a build program that
registers the Plotter crate bundle before anything is materialized and
references the Plotter package at an exact version, the frontend's
Dioxus.toml, index.html and Tailwind entry, and the files the build writes
that git ignores (the frontend's Cargo.toml is in
BLUEPRINTS-Plotter-GettingStarted.md). They go on to start-up - a backend
that serves the frontend, the font files and its own API while knowing
nothing about plots, the frontend's root component, and a
Content-Security-Policy under which a WebGPU frontend runs - and to one route
that serves every gallery page of a registry, with the navigation built from
the same registry.

The backend recipes are the server half of the plots' data: wire types in a
library with no web dependency, a deterministic data source, a controller that
answers a validation problem, and a SignalR hub that streams an
`IAsyncEnumerable` until the frontend drops it. The rest cover assets (font
files served from an embedded library with entity tags, read as bytes in the
page, and their notices), state and components (a read-out polled a few times
a second, a phase enum behind buttons, choices that fit a budget), small
browser helpers, web fonts, a local folder of pictures read in the page, and
the notices of the built site. Reach for this file for everything that is not
a plot itself.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Lay out a sample with its own solution: build program, backend projects and tests](#lay-out-a-sample-with-its-own-solution-build-program-backend-projects-and-tests)
- [Keep Dioxus.toml, index.html and tailwind.css minimal](#keep-dioxustoml-indexhtml-and-tailwindcss-minimal)
- [Know which frontend files the build writes and git ignores](#know-which-frontend-files-the-build-writes-and-git-ignores)
- [Register the Plotter crate bundle in the build program before anything is materialized](#register-the-plotter-crate-bundle-in-the-build-program-before-anything-is-materialized)
- [Reference the Plotter package from the build program at an exact version](#reference-the-plotter-package-from-the-build-program-at-an-exact-version)
- [Host a plotting frontend from a backend that knows nothing about plots](#host-a-plotting-frontend-from-a-backend-that-knows-nothing-about-plots)
- [Start the frontend: set-up call, fonts as a shared resource, stylesheet, icon and router](#start-the-frontend-set-up-call-fonts-as-a-shared-resource-stylesheet-icon-and-router)
- [Write a Content-Security-Policy that lets a WebGPU frontend run](#write-a-content-security-policy-that-lets-a-webgpu-frontend-run)
- [Serve every gallery page from one route with a validated slug](#serve-every-gallery-page-from-one-route-with-a-validated-slug)
- [Build the navigation from the page registry](#build-the-navigation-from-the-page-registry)
- [Send plot data from the backend as the application's own wire types](#send-plot-data-from-the-backend-as-the-applications-own-wire-types)
- [Make a simulated data source deterministic per reading number](#make-a-simulated-data-source-deterministic-per-reading-number)
- [Serve the plot's history through a controller with a validation problem](#serve-the-plots-history-through-a-controller-with-a-validation-problem)
- [Stream live values from a SignalR hub as an IAsyncEnumerable](#stream-live-values-from-a-signalr-hub-as-an-iasyncenumerable)
- [Read a generated SignalR stream directly and stop it by dropping it](#read-a-generated-signalr-stream-directly-and-stop-it-by-dropping-it)
- [Serve font files from an embedded asset library with entity tags and caching](#serve-font-files-from-an-embedded-asset-library-with-entity-tags-and-caching)
- [Read a file action's bytes in the page and let the browser keep them](#read-a-file-actions-bytes-in-the-page-and-let-the-browser-keep-them)
- [Keep a notices file for the fonts the backend carries](#keep-a-notices-file-for-the-fonts-the-backend-carries)
- [Fetch large data from the backend instead of compiling it in](#fetch-large-data-from-the-backend-instead-of-compiling-it-in)
- [Poll an engine into a read-out signal a few times a second](#poll-an-engine-into-a-read-out-signal-a-few-times-a-second)
- [Drive buttons and status text from a phase enum](#drive-buttons-and-status-text-from-a-phase-enum)
- [Offer only rate and window choices that fit a point budget](#offer-only-rate-and-window-choices-that-fit-a-point-budget)
- [Keep small browser helpers in one module of the application](#keep-small-browser-helpers-in-one-module-of-the-application)
- [Use the plot's font files as web fonts of the page too](#use-the-plots-font-files-as-web-fonts-of-the-page-too)
- [Let a person pick a local folder of reference pictures to compare beside the plots](#let-a-person-pick-a-local-folder-of-reference-pictures-to-compare-beside-the-plots)
- [Write the built site's notices for the platform, WebGpu, Animation and Plotter crates](#write-the-built-sites-notices-for-the-platform-webgpu-animation-and-plotter-crates)

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the frontend's Cargo.toml, the fonts and the first plot, once the application is in place
- [BLUEPRINTS-Plotter-BackendDataEndToEnd.md](BLUEPRINTS-Plotter-BackendDataEndToEnd.md) - the frontend half of the backend's data
- [BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md](BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md) - pages of plots and finished showcase plots
- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - the self-test page and the tests of these libraries
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - split loading of the plotter, and backend and build-program tests, which this sample does not show

---

## Project layout and the build program

### Lay out a sample with its own solution: build program, backend projects and tests

**When you want this.** An application (or a sample inside a library repository)
with a build program, a backend of several projects and their tests, opened as
one solution.

**The shape.** `PlotterDemo.slnx` at the sample's root: a Solution Items folder
for the maintainer README and the notices, a /Build/ folder with the build
program, the backend projects at the top, and a /Tests/ folder. The folders on
disk: `backend/<Project>`, `build/<Program>`, `frontend/`, `tests/<Project>.Tests`.
The sample's solution is outside the repository's root solution.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/PlotterDemo.slnx -->
<Solution>
  <Folder Name="/Solution Items/">
    <File Path="MAINTAINER-README.txt" />
    <File Path="THIRD-PARTY-NOTICES.txt" />
  </Folder>
  <Folder Name="/Build/">
    <Project Path="build/PlotterDemo.BuildFrontend/PlotterDemo.BuildFrontend.csproj" />
  </Folder>
  <Project Path="backend/PlotterDemo.Api/PlotterDemo.Api.csproj" />
  <Project Path="backend/PlotterDemo.Assets/PlotterDemo.Assets.csproj" />
  <Project Path="backend/PlotterDemo.Station/PlotterDemo.Station.csproj" />
  <Folder Name="/Tests/">
    <Project Path="tests/PlotterDemo.Assets.Tests/PlotterDemo.Assets.Tests.csproj" />
    <Project Path="tests/PlotterDemo.Station.Tests/PlotterDemo.Station.Tests.csproj" />
  </Folder>
</Solution>
```

**Watch for.**
- The build program and tests find the sample's folder by looking for
  `PlotterDemo.slnx` above themselves: keep the solution file at the root.
- The frontend is not a project of the solution; the build program builds it.
- `dotnet build PlotterDemo.slnx` builds the backend, the station, the assets, the
  build program and the tests; the frontend needs `dotnet run --project
  build/PlotterDemo.BuildFrontend -- build`.

### Keep Dioxus.toml, index.html and tailwind.css minimal

**Also seen in.** every WebPlatform sample frontend.

**When you want this.** The frontend's page shell and tool settings: what `dx`
needs, the HTML the application mounts into, and the Tailwind entry.

**The shape.** Dioxus.toml sets only the application name and the page title
(which fills `{app_title}` in index.html). index.html carries the meta tags, a
fixed-path icon link (the same path the root component's unhashed asset serves)
and `<div id="main">`. tailwind.css imports Tailwind and points `@source` at the
Rust sources, so classes written in `rsx!` are generated into
`assets/generated/tailwind.css` by the build.

**Code.**

```toml
# From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/Dioxus.toml
# Settings for `dx` (the Dioxus build tool). Only the page title is set here (it fills `{app_title}` in index.html).
[application]
name = "plotterdemo"

[web.app]
title = "PlotterDemo"
```

```html
<!-- From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/index.html -->
<!DOCTYPE html>
<html lang="en" class="scheme-light bg-white">
    <head>
        <title>{app_title}</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
        <link rel="icon" type="image/x-icon" href="/assets/favicon.ico">
    </head>
    <body class="min-h-dvh bg-white font-sans text-slate-900 antialiased">
        <div id="main"></div>
    </body>
</html>
```

```css
/* From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/tailwind.css */
@import "tailwindcss";
@source "./src/**/*.rs";
```

**Watch for.**
- Arbitrary values such as `h-[500px] w-[800px]` are how plot sizes are given:
  PlotCanvas fills the element its class sizes.

### Know which frontend files the build writes and git ignores

**Also seen in.** every WebPlatform sample frontend.

**When you want this.** After `generate` the frontend folder holds a cargo
configuration, generated client code and a generated stylesheet. You need to know
they are build output - never edited, never committed - and what the cargo
configuration does.

**The shape.** Each generated folder holds a `.gitignore` the build writes, which
ignores everything including itself. `.cargo/config.toml` is written by the
FrontendBuilder from the build program's `CrateMode`: with
`CrateMode.PlatformCratesOnly` every crate comes from the vendored folder, cargo
is offline, and the shared crate is patched by name to this frontend's own copy.

**Code.**

The cargo configuration the FrontendBuilder writes (build output, shown to explain
it):

```toml
# Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/.cargo/config.toml
# Written by CodeBrix.WebPlatform.FrontendBuilder when the frontend is materialized.
# Build output: never edit it and do not commit it; it is rewritten from the build program's
# options (PlatformFrontendOptions.CrateMode) every time.
#
# CrateMode.PlatformCratesOnly: every crate comes from the vendored folder (the platform's crates
# and those of the crate bundles the build program registered) and cargo never uses the network.
# A crate that is not in that folder is an error; to add crates of the application's own, switch
# the build program to CrateMode.ApplicationAddsCrates.
[source.crates-io]
replace-with = "codebrix-webplatform-crates"
# ...
[net]
offline = true
# ...
[patch.crates-io]
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
codebrix-webplatform-types = { path = "platform/codebrix-webplatform/types" }
```

The ignore files:

```toml
# From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/generated/.gitignore
# Written by CodeBrix.WebPlatform.BackendMapper: this folder is generated code (build output).
# Git ignores everything in it, this file included. Never edit or commit what is here; it is
# generated again from the backend, and this file is written again when it is missing.
*
```

```toml
# From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/assets/generated/.gitignore
# Written by CodeBrix.WebPlatform.FrontendBuilder: this folder is build output.
# Git ignores everything in it, this file included. Never edit or commit what is here; the
# build writes this file again when it is missing.
*
```

**Watch for.**
- A crate of the application's own that is not in the vendored folder is an error
  in this mode; switch the build program to `CrateMode.ApplicationAddsCrates` to
  add one.
- After `generate`, plain `cargo check --target wasm32-unknown-unknown` works in
  the frontend folder, offline (MAINTAINER-README BUILDING AND RUNNING).

### Register the Plotter crate bundle in the build program before anything is materialized

**Also seen in.** GraphicsDemo's build program registers WebGpu, Graphics and Animation bundles the same way.

**When you want this.** Your frontend names `codebrix-plotter`; the crate reaches
it only through the Plotter package's crate bundle, which the BUILD PROGRAM must
register. Without it cargo reports "no matching package".

**The shape.** The build program references the FrontendBuilder and the Plotter
package. `Main` calls `PlotterCrates.Register()` first (it registers the WebGpu and
Animation bundles before its own), finds the sample's folder, creates a
`PlatformFrontend` with the frontend folder, the backend project,
`CrateMode.PlatformCratesOnly` and the `devtools` feature for `serve` only
(`ServeFeatures`), and dispatches the commands `check`, `generate`,
`build [--debug]`, `run [--debug]` and `serve`. After materializing it prints what
each bundle added and shared.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/build/PlotterDemo.BuildFrontend/Program.cs
public static class Program
{
    private const string Url = "http://localhost:5290";

    private const string Usage = """
        Usage: dotnet run --project build/PlotterDemo.BuildFrontend -- <command>

          check            say what this machine has and what it lacks for a build
          generate         write the generated client code, the shared crate and the crates (the
                           platform's and the plotter's bundles) into the frontend (after this, plain
                           cargo works there)
          build [--debug]  generate, then build the frontend into the backend project's
                           frontend-built folder
          run [--debug]    build, then start the backend (http://localhost:5290/)
          serve            generate, then run `dx serve` (hot reload)
        """;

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

        // The crate bundles: registered BEFORE anything is materialized, or the frontend's dependency on
        // codebrix-plotter is "no matching package". The plotter's Register() registers the WebGpu and Animation
        // bundles first.
        PlotterCrates.Register();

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
                    await BuildAsync(frontend, root, configuration, stop.Token);
                    return 0;

                case "run":
                    await BuildAsync(frontend, root, configuration, stop.Token);
                    return Run("dotnet", $"run --project \"{BackendProject(root)}\" --configuration Release --no-launch-profile --urls {Url}", root);

                case "serve":
                    await MaterializeAsync(frontend, stop.Token);
                    return await frontend.ServeAsync(stop.Token);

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

    /// <summary>
    /// The sample's one frontend application, frontend/, without a name: it is served at the site root, and the
    /// backend answers every path its API does not with the application's page.
    /// </summary>
    /// <param name="root">The sample's folder.</param>
    /// <param name="output">Where progress is written.</param>
    /// <returns>The options for the platform's FrontendBuilder.</returns>
    public static PlatformFrontendOptions CreateOptions(string root, TextWriter output) => new PlatformFrontendOptions
    {
        FrontendDirectory = Path.Combine(root, "frontend"),
        BackendProjectPath = BackendProject(root),
        CrateMode = CrateMode.PlatformCratesOnly,
        // `serve` builds with the frontend's "devtools" feature (dioxus/devtools: hot reload); no other build does.
        ServeFeatures = { "devtools" },
        Output = output,
    };

    private static async Task MaterializeAsync(PlatformFrontend frontend, CancellationToken cancellationToken)
    {
        var materialized = await frontend.MaterializeAsync(cancellationToken);
        // What each crate bundle brought: the crates it added to the vendor folder, and the ones the platform (or an
        // earlier bundle) already carried identically, of which one copy is kept.
        foreach (var bundle in materialized.CrateBundles)
        {
            Console.WriteLine($"  crate bundle \"{bundle.Name}\" from {bundle.Origin}: {bundle.AddedCrates.Count} crates added, {bundle.SharedCrates.Count} shared");
            Console.WriteLine("    added:  " + string.Join(", ", bundle.AddedCrates));
        }
    }
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/build/PlotterDemo.BuildFrontend/Program.cs
    private static string BackendProject(string root)
        => Path.Combine(root, "backend", "PlotterDemo.Api", "PlotterDemo.Api.csproj");

    /// <summary>
    /// The sample's folder (the one with PlotterDemo.slnx): above the program's own folder, or - when the program was
    /// built elsewhere, with --artifacts-path - the current folder or one above it.
    /// </summary>
    private static string FindSampleRoot()
    {
        foreach (var start in new[] { AppContext.BaseDirectory, Directory.GetCurrentDirectory() })
        {
            for (var directory = new DirectoryInfo(start); directory != null; directory = directory.Parent)
            {
                if (File.Exists(Path.Combine(directory.FullName, "PlotterDemo.slnx")))
                {
                    return directory.FullName;
                }
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with PlotterDemo.slnx) was not found above " + AppContext.BaseDirectory + " or the current folder. Run the build program from inside the sample's folder.");
    }

    private static int Run(string program, string arguments, string workingDirectory)
    {
        using var process = Process.Start(new ProcessStartInfo(program, arguments) { WorkingDirectory = workingDirectory, UseShellExecute = false });
        process.WaitForExit();
        return process.ExitCode;
    }
```

**Watch for.**
- Register BEFORE `MaterializeAsync` (and before any build or serve that
  materializes); calling it again changes nothing.
- `FindSampleRoot` looks above the program's folder AND the current folder, so the
  program also works when built elsewhere with `--artifacts-path`.
- A `FrontendBuildException` is caught, its message printed, and the program
  exits with 1.

### Reference the Plotter package from the build program at an exact version

**When you want this.** The build program's project file: which packages it takes,
how the versions are kept in step, and how the host tools for the machine are
picked.

**The shape.** One property holds the platform's version (the same in the build
program, the backend and the station project); one holds the Plotter package's,
referenced with an exact range `[..]`. The Plotter package pins the WebGpu family
itself. The host-tools package (dx and wasm-bindgen) is named once per operating
system and architecture, each under a condition. The application's own project
file is the source of truth for the versions.

**Code.**

```xml
<!-- Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/build/PlotterDemo.BuildFrontend/PlotterDemo.BuildFrontend.csproj -->
  <PropertyGroup>
    <!--
      ONE version for every CodeBrix.WebPlatform package (the same as in the backend's project file), and the version of
      this repository's Plotter package. The sample takes this repository's package as a PACKAGE, never as a project
      reference into src/: it consumes it exactly as any application does. The Plotter package pins the WebGpu family
      (through WebGpu.Animation) exactly, so it needs no version here. ...
    -->
    <WebPlatformPackageVersion>...</WebPlatformPackageVersion>
    <PlotterPackageVersion>...</PlotterPackageVersion>
  </PropertyGroup>

  <ItemGroup>
    <!--
      CodeBrix.WebPlatform.FrontendBuilder brings Core, BackendMapper, WasmShrink (wasm-opt), CodeBrix.LibGit2 and
      CodeBrix.RustTools with it, and copies the platform's crates beside this program (frontend-crates/).
    -->
    <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder" Version="$(WebPlatformPackageVersion)" />
    <!--
      The plot crate (codebrix-plotter) as a crate bundle, and through the package's own dependencies the WebGpu and
      Animation bundles it builds on: each package copies its archive and notices beside this program, and Program
      registers them (PlotterCrates.Register()) before materializing.
    -->
    <PackageReference Include="CodeBrix.WebPlatform.Plotter" Version="[$(PlotterPackageVersion)]" />
  </ItemGroup>

  <!--
    dx and wasm-bindgen: the host-tools package of the machine this program is built and run on. All five are named,
    each only on its own platform; the package copies its programs beside this program (frontend-tools/<rid>/).
  -->
  <ItemGroup Condition="$([MSBuild]::IsOSPlatform('Linux')) And '$([System.Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture)' == 'X64'">
    <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder.LinuxX64" Version="$(WebPlatformPackageVersion)" />
  </ItemGroup>
  <!-- ... the same for LinuxArm64, WindowsX64, MacOSArm64 and MacOSX64 -->
```

**Watch for.**
- Reference the Plotter package from the build program only, never from the
  backend or a library: its crate folder is copied beside the program that
  references it (AGENT-README COMMON PITFALLS).
- Keep the platform version equal in every project that names it (here three:
  the build program, PlotterDemo.Api and PlotterDemo.Station); a FrontendBuilder of
  another platform version than the one the Plotter package pins is a NuGet
  conflict.
- In C#, `using CodeBrix.WebPlatform.Plotter;` - the package identifier is not a
  namespace.

## Startup and security

### Host a plotting frontend from a backend that knows nothing about plots

**Also seen in.** GraphicsDemo.Api and AudioDemo's backend follow the same two-call shape.

**When you want this.** Your application plots data. The backend's job is still
only data and files: it serves the frontend, the font files and its own API, and
sends data as its own wire types. No backend package of the family knows about
plots.

**The shape.** `Program.Main` registers controllers, one singleton per library
(the font library, the weather station), `TimeProvider.System` for the hub's
waits, SignalR, then the platform's first call `AddPlatformBackend` with the CSP
and `CompressResponses = ResponseCompression.FileAnswers` (fonts are public
`[WireFile]` answers that hold no user's data). After `Build`, the second call
`UsePlatformBackend` (security headers, request-marker check, the frontend at the
site root), then routing, controllers and the hub at the path its `[WireHub]`
declares.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Program.cs
/// <summary>
/// The one backend of the PlotterDemo sample: the host of its frontend application (built into frontend-built/, served
/// at the site root), of the fonts the frontend draws its plots with (api/fonts) and of a simulated weather station
/// (PlotterDemo.Station): its history by a request (api/station/history) and its live readings by a SignalR stream
/// (/api/hubs/station). Nothing here knows about plots: a plot is the frontend's business, and the data for one travels
/// as the application's own types like any data.
/// </summary>
public partial class Program
{
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU needs nothing more: the frontend
    /// draws through the browser's WebGPU API from its own WebAssembly, with no script of its own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

    /// <summary>Starts the backend.</summary>
    /// <param name="args">Command-line arguments.</param>
    public static void Main(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        builder.Services.AddControllers();
        // The fonts of the frontend (TrueType files, served unchanged).
        builder.Services.AddSingleton<FontLibrary>();
        // The simulated weather station (it keeps no state) and the clock its live stream waits on.
        builder.Services.AddSingleton<WeatherStation>();
        builder.Services.AddSingleton(TimeProvider.System);
        // SignalR, for the station's live readings (StationHub).
        builder.Services.AddSignalR();
        // The platform's backend library, first call. Fonts ([WireFile] answers) are public files that hold no user's
        // data, so they are compressed as they are sent.
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, and the frontend application (no name: it is
        // served at the site root, every path the backend's API does not answer going to its index.html).
        app.UsePlatformBackend();
        // The controllers (FontsController: api/fonts; StationController: api/station) and the hub (StationHub, below
        // /api/hubs, where the platform checks the Origin of every hub request).
        app.UseRouting();
        app.MapControllers();
        app.MapHub<StationHub>(WireHubAttribute.GetPath(typeof(StationHub)));
        app.Run();
    }
}
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/WireDeclarations.cs
using CodeBrix.WebPlatform.Core.Mapping;

//What this backend declares about itself for the generated frontend code: the value every
//state-changing request must carry in X-Requested-With. The platform's backend library reads it
//back from here, and the generated client code of the frontend application sends it.
[assembly: WireRequestMarker("PlotterDemo")]
```

The backend project: static web assets off so a development or test host serves
exactly the built frontend folder, the Backend package, and the two libraries:

```xml
<!-- Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/PlotterDemo.Api.csproj -->
    <!--
      The built frontend application is build output in frontend-built/ (written by the build program; it ignores
      itself in git), which the Backend package serves and carries into the build and publish output. The SDK's
      static-web-assets layer is switched off so that a development or test host serves exactly that folder.
    -->
    <StaticWebAssetsEnabled>false</StaticWebAssetsEnabled>
    <!-- ... -->
    <WebPlatformPackageVersion>...</WebPlatformPackageVersion>
  <!-- ... -->
  <ItemGroup>
    <!-- The platform's backend library; it brings CodeBrix.WebPlatform.Core with it. Nothing on the backend knows plots. -->
    <PackageReference Include="CodeBrix.WebPlatform.Backend" Version="$(WebPlatformPackageVersion)" />
  </ItemGroup>
```

```xml
<!-- From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/PlotterDemo.Api.csproj -->
  <ItemGroup>
    <!-- The sample's fonts (PlotterDemo.Assets), which FontsController serves. -->
    <ProjectReference Include="..\PlotterDemo.Assets\PlotterDemo.Assets.csproj" />
    <!-- The simulated weather station (PlotterDemo.Station): its wire types and readings, which StationController and StationHub send. -->
    <ProjectReference Include="..\PlotterDemo.Station\PlotterDemo.Station.csproj" />
  </ItemGroup>
```

**Watch for.**
- `MapHub` after `UsePlatformBackend`, at `WireHubAttribute.GetPath(typeof(..))`:
  the hub lives below /api/hubs, where the platform checks the Origin of every hub
  request.
- The frontend has no name in the build program, so it is served at the site root
  and every path the API does not answer goes to its index.html.

### Start the frontend: set-up call, fonts as a shared resource, stylesheet, icon and router

**When you want this.** The root of a plotting frontend: everything every page
needs before it shows a plot - the platform's REST client, the fonts every plot
draws its text in, any application-wide context - and the stylesheet and icon.

**The shape.** `main` keeps the query the page was opened with (the platform's
`codebrix_webplatform::browser::capture_opened_query`, before the router drops
it) and launches `App`. `App` runs the
generated `configure_platform` once (`use_hook`), starts the font download as a
`use_resource` and puts the RESOURCE (not its value) into context so every page
can read its state, provides the reference-pictures context, links the generated
Tailwind stylesheet and the icon, and renders the router.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/main.rs
//! The PlotterDemo application, served at the site root: the CodeBrix.WebPlatform plotter (`codebrix-plotter`) as a
//! gallery - one page per feature group of the reference catalogue, each plot named by its catalogue id (pages/mod.rs
//! says how to add a page) -, a custom-elements page (a series, an axis and an annotation written in this application
//! against the plotter's public traits, custom/), an interaction page (pan, zoom, tracker and reset with the web bindings, and the desktop
//! preset), a station page whose data comes from the backend as the application's own types (a request and a SignalR
//! stream, pages/station.rs), and a self-test page (`/self-test`) that runs every check without a person (one PASS or FAIL line per
//! check, in the page and the console, and a summary in the page's title, "DONE n passed, m failed").
//!
//! Every plot is a `PlotCanvas` (the package's component): a model in, the fonts, and a size from the page's CSS.

mod custom;
mod fonts;
mod generated;
mod layout;
mod pages;
mod reference;
mod routes;
mod selftest;
mod shell;
mod web;

use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::prelude::*;

use crate::routes::Route;

/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed path `index.html`
/// also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    // Keeps the query the page was opened with (`?only=`, `?bench=`), before the router rewrites the address to its
    // route and drops the query.
    codebrix_webplatform::browser::capture_opened_query();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    // The fonts, fetched once from the backend (fonts.rs) and shared by every plot.
    let fonts: Resource<Result<FontRegistry, String>> = use_resource(fonts::load_fonts);
    use_context_provider(|| fonts);
    // The reference pictures a person may choose on a gallery page (reference.rs), shared by every gallery page.
    reference::provide();
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        Router::<Route> {}
    }
}
```

**Watch for.**
- The icon asset is declared without a hash suffix so its path is the fixed one
  `index.html` already links, and the browser finds it before the application has
  started.
- The fonts are a `Resource<Result<FontRegistry, String>>`: pages wait on it with
  `use_fonts()` and show `FontsPending` (loading, or the error) meanwhile.

**See also.** "Register the plot fonts once and share them with every plot" in
BLUEPRINTS-Plotter-GettingStarted.md.

### Write a Content-Security-Policy that lets a WebGPU frontend run

**When you want this.** A WebPlatform site serves a strict CSP. A plotting frontend
compiles WebAssembly and draws through WebGPU; you need to know what it adds.

**The shape.** Everything from the site itself; `'wasm-unsafe-eval'` in
`script-src` so the browser may compile WebAssembly; `img-src 'self' data:` for
data addresses; nothing for WebGPU, which the frontend reaches from its own
WebAssembly with no script of its own.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Program.cs
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU needs nothing more: the frontend
    /// draws through the browser's WebGPU API from its own WebAssembly, with no script of its own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Program.cs
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
```

**Watch for.**
- Under this CSP a Dioxus `document::Title` cannot change the title (it runs
  script text); set titles through web-sys, as the platform's
  `codebrix_webplatform::browser::set_title` does (the self-test page uses it).

## Routing and navigation

### Serve every gallery page from one route with a validated slug

**When you want this.** Your application has many pages of the same kind (here:
one gallery page per feature group, from a registry). Writing a route per page
does not scale; one parameterised route whose segment must name a registered page
does.

**The shape.** The route enum has `#[route("/gallery/:slug")] Gallery { slug:
GallerySlug }`. `GallerySlug` implements `FromStr` (accepting only a registered
slug) and `Display`, so the router parses and prints it: an address that names
no registered page fails to parse. The `Gallery` component still handles an
unknown slug gracefully with a message element.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/routes.rs
//! The pages, inside the one layout (`SiteLayout`). Gallery pages share ONE route (`/gallery/<slug>`) and come from
//! the registry in pages/mod.rs, so adding one needs no line here.

use dioxus::prelude::*;

use crate::custom::CustomElementsPage;
use crate::layout::SiteLayout;
use crate::pages::export::ExportPage;
use crate::pages::interaction::InteractionPage;
use crate::pages::animation::AnimationPage;
use crate::pages::live::LivePage;
use crate::pages::station::StationPage;
use crate::pages::text_rendering::TextRenderingPage;
use crate::selftest::SelfTest;
use crate::shell::{Gallery, GallerySlug, Home};

/// The pages.
#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteLayout)]
        #[route("/")]
        Home {},
        #[route("/gallery/:slug")]
        Gallery { slug: GallerySlug },
        #[route("/station")]
        StationPage {},
        #[route("/custom")]
        CustomElementsPage {},
        #[route("/export")]
        ExportPage {},
        #[route("/interaction")]
        InteractionPage {},
        #[route("/live")]
        LivePage {},
        #[route("/animation")]
        AnimationPage {},
        #[route("/text")]
        TextRenderingPage {},
        #[route("/self-test")]
        SelfTest {},
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
/// The address segment of a gallery page (its slug). Read from the address, it must be a registered page's.
#[derive(Clone, Debug, PartialEq)]
pub struct GallerySlug(pub String);

impl std::str::FromStr for GallerySlug {
    type Err = String;

    fn from_str(s: &str) -> Result<GallerySlug, String> {
        match page(s) {
            Some(_) => Ok(GallerySlug(s.to_string())),
            None => Err(format!("There is no gallery page \"{s}\".")),
        }
    }
}

impl std::fmt::Display for GallerySlug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
```

**Watch for.**
- `#[rustfmt::skip]` keeps the nesting under `#[layout(SiteLayout)]` readable.
- `GallerySlug` derives `Clone`, `Debug` and `PartialEq` and implements `FromStr`
  and `Display`: the router parses the segment with the first and writes links
  with the second.

### Build the navigation from the page registry

**When you want this.** New registry pages should appear in the navigation without
an edit to the layout, with the current page marked.

**The shape.** The one layout iterates `PAGES` and makes a `Link` per page to
`Route::Gallery { slug }`, then links the fixed pages; `active_class` marks the
current one. `Outlet::<Route>` renders the page.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/layout.rs
//! The one layout: the navigation (the gallery's pages from the registry, then the station page, the custom-elements
//! page, the export, interaction, live and animation pages, the text-rendering page and the self-test) and the page.

use dioxus::prelude::*;

use crate::pages::PAGES;
use crate::routes::Route;
use crate::shell::GallerySlug;

/// The layout around every page.
#[component]
pub fn SiteLayout() -> Element {
    rsx! {
        div { class: "min-h-dvh",
            header { class: "border-b border-slate-200 bg-slate-50",
                nav { id: "site-nav", class: "mx-auto flex max-w-[1700px] flex-wrap gap-x-4 gap-y-1 px-4 py-3 text-sm",
                    Link { to: Route::Home {}, class: "font-semibold text-indigo-700", "PlotterDemo" }
                    for page in PAGES.iter() {
                        Link { to: Route::Gallery { slug: GallerySlug(page.slug.to_string()) }, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "{page.title}" }
                    }
                    Link { to: Route::StationPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Station data" }
                    Link { to: Route::CustomElementsPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Custom elements" }
                    Link { to: Route::ExportPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Export" }
                    Link { to: Route::InteractionPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Interaction" }
                    Link { to: Route::LivePage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Live signals" }
                    Link { to: Route::AnimationPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Animation" }
                    Link { to: Route::TextRenderingPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Text rendering" }
                    Link { to: Route::SelfTest {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Self-test" }
                }
            }
            main { class: "mx-auto max-w-[1700px] px-4 py-6", Outlet::<Route> {} }
        }
    }
}
```

The start page lists the same registry with each page's description:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
/// The start page: what the sample is, and the gallery's pages.
#[component]
pub fn Home() -> Element {
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "PlotterDemo" }
        p { class: "mt-2 max-w-3xl text-slate-600",
            "Plots drawn through WebGPU by the CodeBrix.WebPlatform plotter. Each gallery page shows one feature group; every plot carries its catalogue id, so it can be looked at beside the reference picture of the same model (choose the pictures' folder on a gallery page)."
        }
        p { class: "mt-2 max-w-3xl text-slate-600",
            "The "
            Link { to: Route::StationPage {}, class: "text-indigo-700", "station page" }
            " plots data from the backend: a batch of readings fetched with a request, then readings streamed over SignalR - the application's own types, put into a plot model by the frontend."
        }
        p { class: "mt-2 max-w-3xl text-slate-600",
            "The "
            Link { to: Route::CustomElementsPage {}, class: "text-indigo-700", "custom-elements page" }
            " shows a series, an axis and an annotation written in this application against the plotter's public traits, working with pan, zoom, the tracker and the hit test."
        }
        ul { class: "mt-4 list-disc pl-6",
            for p in PAGES.iter() {
                li { Link { to: Route::Gallery { slug: GallerySlug(p.slug.to_string()) }, class: "text-indigo-700", "{p.title}" } " - {p.description}" }
            }
        }
    }
}
```

## Backend data, the contract and live updates

### Send plot data from the backend as the application's own wire types

**Also seen in.** AGENT-README "DATA FROM A BACKEND: YOUR OWN WIRE TYPES -> A
PlotModel" (excerpts of these files)

**When you want this.** A plot in the frontend needs data the backend owns. The
plotter is a frontend-only library: no backend package knows about plots and no
plot description travels, so the backend sends ordinary data.

**The shape.** A small backend library holds the wire types - plain classes
marked `[WireRequired]` (from the platform's Core package) - and the code that
makes the data. The API project's controller and hub return those types; the
build generates matching Rust structs (`SensorReading`, `ReadingBatch`) and the
client calls. A `DateTimeOffset` travels as RFC 3339 text.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Station/SensorReading.cs
using System;
using CodeBrix.WebPlatform.Core.Mapping;

namespace PlotterDemo.Station;

/// <summary>
/// One reading of the weather station: when it was taken and what the sensors measured. A wire type of the
/// application's own (the frontend's generated client has a struct of the same shape); nothing in it knows about
/// plots - the frontend decides what to draw from it.
/// </summary>
[WireRequired]
public sealed class SensorReading
{
    /// <summary>The reading's number: 0 for the station's first reading, one more for each reading after it.</summary>
    public long Sequence { get; set; }

    /// <summary>When the reading was taken (UTC; on the wire an ISO 8601 / RFC 3339 text).</summary>
    public DateTimeOffset TakenAt { get; set; }

    /// <summary>The air temperature, in degrees Celsius.</summary>
    public double TemperatureCelsius { get; set; }

    /// <summary>The relative humidity, in percent.</summary>
    public double HumidityPercent { get; set; }

    /// <summary>The dew point, in degrees Celsius (from the temperature and the humidity).</summary>
    public double DewPointCelsius { get; set; }
}
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Station/ReadingBatch.cs
using System.Collections.Generic;
using CodeBrix.WebPlatform.Core.Mapping;

namespace PlotterDemo.Station;

/// <summary>
/// A batch of the weather station's readings, oldest first, with what a client needs to follow on from it: the
/// station's name and the time between two readings.
/// </summary>
[WireRequired]
public sealed class ReadingBatch
{
    /// <summary>The station's name.</summary>
    public string StationName { get; set; }

    /// <summary>The time between two readings, in milliseconds.</summary>
    public int IntervalMilliseconds { get; set; }

    /// <summary>The readings, oldest first; the next one the station takes is the last one's sequence plus one.</summary>
    public IReadOnlyList<SensorReading> Readings { get; set; } = [];
}
```

The library references only the platform's Core package (the project file is
the source of truth for the exact package and version):

```xml
<!-- Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Station/PlotterDemo.Station.csproj -->
<!--
  The sample's simulated weather station: the backend's own application data (its wire types and a deterministic
  generator), which the backend sends to the frontend like any data - by a request and a SignalR stream. Nothing here
  knows about plots. No ASP.NET: only the platform's Core package, for the contract attributes ([WireRequired]).
-->
<ItemGroup>
  <PackageReference Include="CodeBrix.WebPlatform.Core" Version="..." />
</ItemGroup>
```

What the build generates from those classes (generated code, shown only so you
know what the frontend receives):

```rust
// Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/generated/models.rs
/// `PlotterDemo.Station.ReadingBatch`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingBatch {
    pub station_name: String,
    pub interval_milliseconds: i32,
    pub readings: Vec<SensorReading>,
}

/// `PlotterDemo.Station.SensorReading`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorReading {
    pub sequence: i64,
    pub taken_at: String,
    pub temperature_celsius: f64,
    pub humidity_percent: f64,
    pub dew_point_celsius: f64,
}
```

**Watch for.** The station's project file says the platform version must be the
same in the backend's, the build program's and the station's project files.

### Make a simulated data source deterministic per reading number

**When you want this.** A demo or test backend that produces "live" data without
hardware, where every run, every client and every test sees the same values,
and a client that has readings up to n can ask for the stream from n + 1.

**The shape.** `WeatherStation` keeps no state: reading n is a fixed function of n
(slow and quick waves plus noise that is a SplitMix64 hash of n), taken at a
fixed start time plus n intervals. `Readings(first, count)` and `History(count)`
validate their arguments with `ArgumentOutOfRangeException.ThrowIfNegative` /
`ThrowIfGreaterThan`. It is registered as a singleton. The class lives in
`PlotterDemo.Station`, a library with no web dependency that holds the wire
types too (see "Send plot data from the backend as the application's own wire
types"). The formulas are sample content; the arrangement is the point.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Station/WeatherStation.cs
/// <summary>
/// The sample's simulated weather station. It has no sensors: reading number n is a fixed function of n (slow and
/// quick waves plus a little pseudo-random noise that also depends on n alone), taken at <see cref="Start"/> plus n
/// times <see cref="IntervalMilliseconds"/>. So every run, every client and every test sees the same readings, and a
/// client that has readings up to n asks for the stream from n + 1. Thread-safe (it keeps no state).
/// </summary>
public sealed class WeatherStation
{
    /// <summary>The station's name.</summary>
    public const string Name = "Harbour weather station (simulated)";

    /// <summary>The time between two readings, in milliseconds (four readings a second).</summary>
    public const int IntervalMilliseconds = 250;

    /// <summary>The most readings one batch holds.</summary>
    public const int MaximumBatchSize = 10000;

    /// <summary>When reading 0 was taken: 2026-11-01 00:00:00 UTC.</summary>
    public static readonly DateTimeOffset Start = new DateTimeOffset(2026, 11, 1, 0, 0, 0, TimeSpan.Zero);

    /// <summary>Reading number <paramref name="sequence"/>.</summary>
    /// <param name="sequence">The reading's number (0 or more).</param>
    /// <returns>The reading.</returns>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="sequence"/> is negative.</exception>
    public SensorReading Reading(long sequence)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(sequence);
        double seconds = sequence * (IntervalMilliseconds / 1000.0);
        double temperature = 12 + (3 * Math.Sin(2 * Math.PI * seconds / 90)) + (0.8 * Math.Sin(2 * Math.PI * seconds / 13)) + (0.25 * Noise(sequence, 1));
        double humidity = Math.Clamp(72 - (10 * Math.Sin((2 * Math.PI * seconds / 90) + 0.5)) + (1.5 * Noise(sequence, 2)), 1, 100);
        return new SensorReading
        {
            Sequence = sequence,
            TakenAt = Start.AddMilliseconds(sequence * (double)IntervalMilliseconds),
            TemperatureCelsius = Math.Round(temperature, 2),
            HumidityPercent = Math.Round(humidity, 2),
            DewPointCelsius = Math.Round(DewPoint(temperature, humidity), 2),
        };
    }

    /// <summary>The readings <paramref name="first"/> to <paramref name="first"/> + <paramref name="count"/> - 1, oldest first.</summary>
    /// <param name="first">The first reading's number (0 or more).</param>
    /// <param name="count">How many (0 to <see cref="MaximumBatchSize"/>).</param>
    /// <returns>The readings.</returns>
    /// <exception cref="ArgumentOutOfRangeException">An argument is out of its range.</exception>
    public IReadOnlyList<SensorReading> Readings(long first, int count)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(first);
        ArgumentOutOfRangeException.ThrowIfNegative(count);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(count, MaximumBatchSize);
        var readings = new List<SensorReading>(count);
        for (long n = first; n < first + count; n++)
        {
            readings.Add(Reading(n));
        }

        return readings;
    }

    /// <summary>A batch of the station's first <paramref name="count"/> readings (its history), with its name and interval.</summary>
    /// <param name="count">How many readings (0 to <see cref="MaximumBatchSize"/>).</param>
    /// <returns>The batch.</returns>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="count"/> is out of its range.</exception>
    public ReadingBatch History(int count) => new ReadingBatch
    {
        StationName = Name,
        IntervalMilliseconds = IntervalMilliseconds,
        Readings = Readings(0, count),
    };

    /// <summary>The dew point (Magnus formula) of a temperature in degrees Celsius and a relative humidity in percent.</summary>
    internal static double DewPoint(double temperatureCelsius, double humidityPercent)
    {
        const double a = 17.62;
        const double b = 243.12;
        double gamma = Math.Log(humidityPercent / 100) + (a * temperatureCelsius / (b + temperatureCelsius));
        return b * gamma / (a - gamma);
    }

    /// <summary>A pseudo-random value in [-1, 1) that depends only on the reading's number and a channel (SplitMix64).</summary>
    internal static double Noise(long sequence, int channel)
    {
        unchecked
        {
            ulong z = ((ulong)sequence * 0x9E3779B97F4A7C15UL) + ((ulong)channel * 0xBF58476D1CE4E5B9UL) + 0x94D049BB133111EBUL;
            z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
            z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
            z ^= z >> 31;
            return ((z >> 11) / (double)(1UL << 53) * 2) - 1;
        }
    }
}
```

**Watch for.**
- A `DateTimeOffset` travels as RFC 3339 text; the frontend reads it with the
  `time` crate's `parsing` feature and converts to the date axis' day numbers.
- Deterministic data makes the self-test's exact checks possible (the stream's
  first reading 250 ms after the history's last).
- The library has its own `InternalsVisibleTo.cs` so the tests reach the
  `internal` helpers (`DewPoint`, `Noise`).

### Serve the plot's history through a controller with a validation problem

**When you want this.** The frontend asks for the last N values to fill a plot
before the live stream starts.

**The shape.** An `[ApiController]` with
`[ProducesResponseType(typeof(ReadingBatch), ..)]` returns the batch; an
out-of-range count returns the platform's standard problem body with
`ApiProblemResult(ApiProblems.Validation(field, message))`. The
generated client exposes it as `station::history(count)`; the type named in
`[ProducesResponseType]` is the generated call's return type.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Controllers/StationController.cs
using CodeBrix.WebPlatform.Backend.Problems;
using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Mvc;
using PlotterDemo.Station;

namespace PlotterDemo.Api.Controllers;

/// <summary>
/// The weather station's history (api/station): a batch of its readings as the application's own wire types
/// (<see cref="ReadingBatch"/>, <see cref="SensorReading"/>). The frontend fetches it with the generated
/// <c>station::history</c> function; the live readings that follow come over the station hub
/// (<see cref="Hubs.StationHub"/>). Nothing here knows about plots: the frontend decides what to draw from the data.
/// </summary>
[ApiController]
[AllowAnonymous]
[Route("api/station")]
public sealed class StationController : ControllerBase
{
    private readonly WeatherStation station;

    /// <summary>Creates the controller.</summary>
    /// <param name="station">The station (one for the backend).</param>
    public StationController(WeatherStation station)
    {
        this.station = station;
    }

    /// <summary>The station's first <paramref name="count"/> readings, oldest first.</summary>
    /// <param name="count">How many readings (1 to 10000).</param>
    /// <returns>The batch, or 400 with the standard problem body when the count is out of range.</returns>
    [HttpGet("history")]
    [ProducesResponseType(typeof(ReadingBatch), StatusCodes.Status200OK)]
    public IActionResult History([FromQuery] int count)
    {
        if (count < 1 || count > WeatherStation.MaximumBatchSize)
        {
            return new ApiProblemResult(ApiProblems.Validation("count", "The count must be from 1 to " + WeatherStation.MaximumBatchSize + "."));
        }

        return Ok(station.History(count));
    }
}
```

```rust
// Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/generated/api.rs
/// `PlotterDemo.Api.Controllers.StationController`
pub mod station {
    use super::*;

    /// `GET /api/station/history` (open to everyone).
    pub async fn history(count: i32) -> ApiResult<ReadingBatch> {
        let query_string = QueryString::new().push("count", count).build();
        client::send_json(Method::GET, &format!("/api/station/history{}", query_string), None, Auth::Public).await
    }
}
```

(The block above is generated code, rewritten on every build.)

**Watch for.**
- The frontend sees a 400 `ApiError` with the field's message; the self-test
  checks it ("Check a generated REST call and its error from the page" in
  BLUEPRINTS-Plotter-TestingPlots.md).

### Stream live values from a SignalR hub as an IAsyncEnumerable

**When you want this.** The backend pushes new values for a plot as they are
taken, the frontend asks for the stream from a given point, and dropping the
stream on the frontend stops the work on the backend.

**The shape.** A hub marked `[WireHub("/api/hubs/station")]` and `[WireRequired]`
derives from `Hub<IStationClient>` (an empty client interface: the hub sends
nothing by itself). `Live(fromSequence, cancellationToken)` validates its
argument (throwing `HubException`) and returns an async iterator that waits one
interval on an injected `TimeProvider` and yields the next reading until
cancelled. The generated client exposes `StationHub::use_hub()` and
`hub.live(from_sequence)` returning a `HubStream<SensorReading>`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Hubs/IStationClient.cs
using CodeBrix.WebPlatform.Core.Mapping;

namespace PlotterDemo.Api.Hubs;

/// <summary>What the station hub sends by itself: nothing. The readings come back as a stream the frontend asks for.</summary>
[WireRequired]
public interface IStationClient
{
}
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Hubs/StationHub.cs
/// <summary>
/// The weather station's live readings (/api/hubs/station): the frontend asks for the stream from a reading number on
/// (the one after the last reading it has) and receives one <see cref="SensorReading"/> every
/// <see cref="WeatherStation.IntervalMilliseconds"/> milliseconds until it drops the stream (which cancels it here).
/// The frontend calls it with the generated <c>StationHub::live</c> function. Nothing here knows about plots.
/// </summary>
[WireHub("/api/hubs/station")]
[AllowAnonymous]
[WireRequired]
public sealed class StationHub : Hub<IStationClient>
{
    private readonly WeatherStation station;
    private readonly TimeProvider time;

    /// <summary>Creates the hub.</summary>
    /// <param name="station">The station (one for the backend).</param>
    /// <param name="time">The clock the stream waits on.</param>
    public StationHub(WeatherStation station, TimeProvider time)
    {
        this.station = station;
        this.time = time;
    }

    /// <summary>The station's readings from number <paramref name="fromSequence"/> on, one each interval, without end.</summary>
    /// <param name="fromSequence">The first reading's number (0 or more).</param>
    /// <param name="cancellationToken">Cancelled when the frontend drops the stream.</param>
    /// <returns>The readings, as they are taken.</returns>
    /// <exception cref="HubException"><paramref name="fromSequence"/> is negative.</exception>
    public IAsyncEnumerable<SensorReading> Live(long fromSequence, CancellationToken cancellationToken)
    {
        if (fromSequence < 0)
        {
            throw new HubException("The first reading's number must be 0 or more.");
        }

        return Readings(fromSequence, cancellationToken);
    }

    private async IAsyncEnumerable<SensorReading> Readings(long fromSequence, [EnumeratorCancellation] CancellationToken cancellationToken)
    {
        for (long n = fromSequence; !cancellationToken.IsCancellationRequested; n++)
        {
            await Task.Delay(TimeSpan.FromMilliseconds(WeatherStation.IntervalMilliseconds), time, cancellationToken);
            yield return station.Reading(n);
        }
    }
}
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Program.cs
        // The simulated weather station (it keeps no state) and the clock its live stream waits on.
        builder.Services.AddSingleton<WeatherStation>();
        builder.Services.AddSingleton(TimeProvider.System);
        // SignalR, for the station's live readings (StationHub).
        builder.Services.AddSignalR();
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Program.cs
        // The controllers (FontsController: api/fonts; StationController: api/station) and the hub (StationHub, below
        // /api/hubs, where the platform checks the Origin of every hub request).
        app.UseRouting();
        app.MapControllers();
        app.MapHub<StationHub>(WireHubAttribute.GetPath(typeof(StationHub)));
```

```rust
// Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/generated/hubs.rs
impl StationHub {
    // ...
    /// A hook: holds the hub's connection for as long as the calling component is mounted.
    pub fn use_hub() -> Self {
        StationHub { connection: signalr::use_hub(&STATION_HUB) }
    }
    // ...
    /// Calls `Live` and reads the items it streams back. Dropping the stream cancels it.
    pub fn live(&self, from_sequence: i64) -> HubStream<SensorReading> {
        self.connection.stream("Live", vec![to_arg(&from_sequence)])
    }
}
```

(Generated code, shown for what it offers.)

**Watch for.**
- The validation sits in `Live`, outside the iterator, so a bad argument fails
  the call at once instead of at the first `MoveNext`.
- `[EnumeratorCancellation]` on the iterator's token is what lets the client's
  cancellation reach the `Task.Delay`.
- Waiting on an injected `TimeProvider` (registered as `TimeProvider.System`)
  keeps the hub testable with a fake clock.
- The hub is mapped at `WireHubAttribute.GetPath(typeof(StationHub))`, below
  `/api/hubs`, where the platform checks the Origin of every hub request.

### Read a generated SignalR stream directly and stop it by dropping it

**When you want this.** You want to check (or use, outside any component) a hub's
streaming method: connect, take items as they come, stop after enough.

**The shape.** `StationHub::connect()` takes a share of the hub's one connection
outside a component (a component would use `StationHub::use_hub()`).
`hub.live(from)` gives a stream; a task spawned with
`wasm_bindgen_futures::spawn_local` pulls `stream.next().await` items into an
`Rc<RefCell<Vec<_>>>`, records the first error, and returns when a shared stop
flag is set - dropping the stream, which cancels it on the backend.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_station.rs
    // The live readings through the generated hub client, read directly.
    let received: Rc<RefCell<Vec<SensorReading>>> = Rc::new(RefCell::new(Vec::new()));
    let failed: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let stop = Rc::new(Cell::new(false));
    let hub = StationHub::connect();
    {
        let mut stream = hub.live(HISTORY_COUNT as i64);
        let (received, failed, stop) = (received.clone(), failed.clone(), stop.clone());
        wasm_bindgen_futures::spawn_local(async move {
            while let Some(item) = stream.next().await {
                match item {
                    Ok(reading) => received.borrow_mut().push(reading),
                    Err(error) => {
                        *failed.borrow_mut() = Some(error.message());
                        return;
                    }
                }
                if stop.get() {
                    return; // dropping the stream cancels it on the backend
                }
            }
        });
    }
    let started = web::now_ms();
    let got_four = wait_for(8.0, || received.borrow().len() >= 4 || failed.borrow().is_some()).await;
    let elapsed = web::now_ms() - started;
    stop.set(true);
    {
        let got = received.borrow();
        let sequences: Vec<i64> = got.iter().map(|r| r.sequence).collect();
        let continues = match (last.as_ref().and_then(data_value), got.first().and_then(data_value)) {
            (Some(a), Some(b)) => (seconds(b - a) - 0.25).abs() < 1e-3,
            _ => false,
        };
        report.check(
            "station stream over SignalR",
            verdict(
                got_four && failed.borrow().is_none() && sequences.iter().take(4).copied().eq(HISTORY_COUNT as i64..HISTORY_COUNT as i64 + 4) && continues,
                format!("{} readings in {elapsed:.0} ms, sequences {sequences:?}, the first 250 ms after the history's last {continues}, error {:?}", got.len(), failed.borrow()),
            ),
        );
    }
```

The backend's streaming method it reads (the whole hub is in "Stream live values
from a SignalR hub as an IAsyncEnumerable"):

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Hubs/StationHub.cs
    /// <summary>The station's readings from number <paramref name="fromSequence"/> on, one each interval, without end.</summary>
    /// <param name="fromSequence">The first reading's number (0 or more).</param>
    /// <param name="cancellationToken">Cancelled when the frontend drops the stream.</param>
    /// <returns>The readings, as they are taken.</returns>
    /// <exception cref="HubException"><paramref name="fromSequence"/> is negative.</exception>
    public IAsyncEnumerable<SensorReading> Live(long fromSequence, CancellationToken cancellationToken)
    {
        if (fromSequence < 0)
        {
            throw new HubException("The first reading's number must be 0 or more.");
        }

        return Readings(fromSequence, cancellationToken);
    }

    private async IAsyncEnumerable<SensorReading> Readings(long fromSequence, [EnumeratorCancellation] CancellationToken cancellationToken)
    {
        for (long n = fromSequence; !cancellationToken.IsCancellationRequested; n++)
        {
            await Task.Delay(TimeSpan.FromMilliseconds(WeatherStation.IntervalMilliseconds), time, cancellationToken);
            yield return station.Reading(n);
        }
    }
```

**Watch for.**
- The stream continues the REST history: the check asks from `HISTORY_COUNT` (the
  number after the history's last reading) and expects the first streamed time
  250 ms after the history's last - the backend's deterministic station makes
  that exact.
- The stop flag is only looked at when an item arrives; for an immediate stop,
  drop the task that owns the stream (the station page cancels its `Task`).

## Assets

### Serve font files from an embedded asset library with entity tags and caching

**Also seen in.** GraphicsDemo.Assets' FontLibrary and FontsController are the same design.

**When you want this.** The frontend needs font bytes (plots draw only in fonts
the application supplies). The backend should serve them unchanged, cacheable,
from files embedded in a library of their own, with no code per font.

**The shape.** `PlotterDemo.Assets` (a plain class library, no ASP.NET, no
package) embeds `Fonts\**\*` with the path below the project as the resource name.
`FontLibrary` lists the embedded `.ttf`/`.otf` resources once, knows each by its
FILE NAME in lower case, refuses two fonts of one name, and reads a font on first
use into a `FontFile` (bytes, content type, a strong SHA-256 ETag) kept in a
`ConcurrentDictionary` of `Lazy`. `FontsController` answers `api/fonts/{file}` as
a `[WireFile]` with a Cache-Control header and the ETag (so a current copy gets
304), or a 404 problem body that lists the fonts.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Assets/PlotterDemo.Assets.csproj -->
  <!--
    No package at all: the fonts are plain files of this project. No ASP.NET either: the backend
    (PlotterDemo.Api) is the one web application of the sample.
  -->

  <ItemGroup>
    <!--
      The fonts of the frontend (TrueType, SIL Open Font License 1.1 - allowed in the sample only, never in a package),
      each family with its original OFL.txt beside it, taken from the CodeBrix.Platform.Fonts.Roboto and
      CodeBrix.Platform.Fonts.OpenSans repositories. Embedded with the path below the project as the resource name
      ("Fonts/roboto/Roboto-Regular.ttf"); FontLibrary finds every .ttf and .otf file there and knows it by its file
      name in lower case ("roboto-regular.ttf"), and the backend serves them unchanged.
    -->
    <EmbeddedResource Include="Fonts\**\*" LogicalName="Fonts/%(RecursiveDir)%(Filename)%(Extension)" />
  </ItemGroup>
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Assets/FontLibrary.cs
/// <summary>
/// The sample's fonts: every TrueType or OpenType file embedded in this assembly below Fonts/ (Fonts/&lt;family&gt;/
/// &lt;file&gt;.ttf, each family with its font's original licence file beside it), found when the library is made, read
/// on first use and kept. A font is known by its FILE NAME in lower case (Fonts/roboto/Roboto-Regular.ttf is
/// "roboto-regular.ttf"): adding a font is adding its file (and its family's licence file and notices entry), with no
/// code to change here. The backend serves the files unchanged; the frontend registers their bytes in the plot's font
/// registry and chooses itself which fonts it asks for. The fonts are SIL Open Font License 1.1 fonts, allowed in the
/// sample only. Every member is safe to call from several threads at once.
/// </summary>
public sealed class FontLibrary
{
    /// <summary>The content type of a TrueType font file.</summary>
    public const string TrueTypeContentType = "font/ttf";

    /// <summary>The content type of an OpenType (CFF) font file.</summary>
    public const string OpenTypeContentType = "font/otf";

    private const string ResourcePrefix = "Fonts/";

    private readonly Assembly assembly = typeof(FontLibrary).Assembly;
    private readonly Dictionary<string, string> resources = new Dictionary<string, string>(StringComparer.Ordinal);
    private readonly ConcurrentDictionary<string, Lazy<FontFile>> fonts = new ConcurrentDictionary<string, Lazy<FontFile>>(StringComparer.Ordinal);

    /// <summary>Finds the embedded fonts (nothing is read yet).</summary>
    /// <exception cref="InvalidOperationException">Two embedded fonts have the same file name.</exception>
    public FontLibrary()
    {
        List<string> names = new List<string>();
        foreach (string resource in assembly.GetManifestResourceNames())
        {
            // The resource name is the path below the project, with '/' on every build machine; a Windows build may write '\'.
            string path = resource.Replace('\\', '/');
            if (!path.StartsWith(ResourcePrefix, StringComparison.Ordinal) || ContentTypeOf(path) == null) continue;
            string name = Path.GetFileName(path).ToLowerInvariant();
            if (resources.TryGetValue(name, out string other))
            {
                throw new InvalidOperationException("Two embedded fonts are named '" + name + "' ('" + other + "' and '" + resource + "'). Rename one: the library finds fonts by file name.");
            }

            resources[name] = resource;
            names.Add(name);
        }

        names.Sort(StringComparer.Ordinal);
        FontNames = names;
    }

    /// <summary>The names of every embedded font - each file name in lower case, such as "roboto-regular.ttf" - in ordinal order.</summary>
    public IReadOnlyList<string> FontNames { get; }

    /// <summary>A font by its name (its file name; any case), read once and kept; null when there is no such font.</summary>
    /// <param name="name">The font's name, such as "roboto-regular.ttf".</param>
    /// <returns>The font file, or null.</returns>
    public FontFile GetFont(string name)
    {
        if (name == null) return null;
        string key = name.ToLowerInvariant();
        if (!resources.TryGetValue(key, out string resource)) return null;
        return fonts.GetOrAdd(key, found => new Lazy<FontFile>(() => new FontFile(found, Read(resource), ContentTypeOf(found)), LazyThreadSafetyMode.ExecutionAndPublication)).Value;
    }

    /// <summary>The content type of a font file by its extension, or null for a file that is not a font.</summary>
    internal static string ContentTypeOf(string path)
    {
        string extension = Path.GetExtension(path);
        if (extension.Equals(".ttf", StringComparison.OrdinalIgnoreCase)) return TrueTypeContentType;
        if (extension.Equals(".otf", StringComparison.OrdinalIgnoreCase)) return OpenTypeContentType;
        return null;
    }

    private byte[] Read(string resource)
    {
        using Stream stream = assembly.GetManifestResourceStream(resource) ?? throw new InvalidOperationException("The embedded resource '" + resource + "' is missing; check the EmbeddedResource items of PlotterDemo.Assets.csproj.");
        using MemoryStream copy = new MemoryStream();
        stream.CopyTo(copy);
        return copy.ToArray();
    }
}
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Assets/FontFile.cs
public sealed class FontFile
{
    /// <summary>Wraps a font file's bytes.</summary>
    /// <param name="name">The font's name: its file name in lower case (for example "roboto-regular.ttf").</param>
    /// <param name="bytes">The file's bytes.</param>
    /// <param name="contentType">The file's content type ("font/ttf" or "font/otf").</param>
    /// <exception cref="ArgumentNullException">An argument is null.</exception>
    public FontFile(string name, byte[] bytes, string contentType)
    {
        ArgumentNullException.ThrowIfNull(name);
        ArgumentNullException.ThrowIfNull(bytes);
        ArgumentNullException.ThrowIfNull(contentType);
        Name = name;
        Bytes = bytes;
        ContentType = contentType;
        ETag = "\"" + Convert.ToHexStringLower(SHA256.HashData(bytes)) + "\"";
    }

    /// <summary>The font's name.</summary>
    public string Name { get; }

    /// <summary>The file's bytes. Never modify them: they are shared by every request.</summary>
    public byte[] Bytes { get; }

    /// <summary>The file's content type ("font/ttf" or "font/otf").</summary>
    public string ContentType { get; }

    /// <summary>The file's size in bytes.</summary>
    public int Length => Bytes.Length;

    /// <summary>A strong entity tag (the quoted lower-case hex SHA-256 of the bytes), for an HTTP ETag header.</summary>
    public string ETag { get; }
}
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Controllers/FontsController.cs
/// <summary>
/// The fonts of the frontend (PlotterDemo.Assets): every embedded TrueType or OpenType file, served unchanged by its file
/// name in lower case (api/fonts/roboto-regular.ttf, api/fonts/roboto-bold.ttf, api/fonts/opensans-regular.ttf), which
/// the frontend fetches with the generated <c>font_file_bytes</c> function and registers in the plots' font registry.
/// The frontend chooses which fonts it asks for; adding a font to the sample is adding its file to
/// PlotterDemo.Assets/Fonts/.
/// </summary>
[ApiController]
[AllowAnonymous]
[Route("api/fonts")]
public sealed class FontsController : ControllerBase
{
    /// <summary>How long a browser may keep a font without asking again (the files never change while the backend runs).</summary>
    public const string FontCacheControl = "public, max-age=3600";

    private readonly FontLibrary library;

    /// <summary>Creates the controller.</summary>
    /// <param name="library">The font library (one for the backend).</param>
    public FontsController(FontLibrary library)
    {
        this.library = library;
    }

    /// <summary>A font file by its name (its file name, such as "roboto-regular.ttf").</summary>
    /// <param name="file">The font's file name.</param>
    /// <returns>The file (font/ttf or font/otf), 304 when the caller's copy is current, or 404 with the standard problem body.</returns>
    [HttpGet("{file}")]
    [WireFile]
    public IActionResult FontFile(string file)
    {
        PlotterDemo.Assets.FontFile font = library.GetFont(file);
        if (font == null) return new ApiProblemResult(ApiProblems.NotFound("There is no font named '" + file + "'. The fonts are: " + string.Join(", ", library.FontNames) + "."));
        Response.Headers.CacheControl = FontCacheControl;
        return File(font.Bytes, font.ContentType, null, new EntityTagHeaderValue(font.ETag));
    }
}
```

**Watch for.**
- A Windows build may write `\` in resource names; the library normalises to `/`.
- `[WireFile]` makes the generated client a bytes call (`font_file_bytes`), and
  with `CompressResponses = FileAnswers` these answers are compressed as sent.
- Adding a font is adding its file (and its family's licence file and notices
  entry); the frontend decides which fonts it asks for.

### Read a file action's bytes in the page and let the browser keep them

**Also seen in.** AudioDemo EffectsController (`effect_bytes` handed to the audio engine); GraphicsDemo FontsController and the model files

**When you want this.** The page's own code needs a file: a font for a canvas,
a sound to decode, model data.

**The shape.** `<name>_bytes` fetches through the shared client (an error
answer becomes an `ApiError`) with the fetch cache mode "no-cache": the
browser may keep the answer and revalidates it each time with the ETag, so an
unchanged file costs a 304. The action decides how long a copy is good
without asking (`Cache-Control`) and gives a strong ETag.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Controllers/FontsController.cs
[ApiController]
[AllowAnonymous]
[Route("api/fonts")]
public sealed class FontsController : ControllerBase
{
    /// <summary>How long a browser may keep a font without asking again (the files never change while the backend runs).</summary>
    public const string FontCacheControl = "public, max-age=3600";

    private readonly FontLibrary library;

    /// <summary>Creates the controller.</summary>
    /// <param name="library">The font library (one for the backend).</param>
    public FontsController(FontLibrary library)
    {
        this.library = library;
    }

    /// <summary>A font file by its name (its file name, such as "roboto-regular.ttf").</summary>
    /// <param name="file">The font's file name.</param>
    /// <returns>The file (font/ttf or font/otf), 304 when the caller's copy is current, or 404 with the standard problem body.</returns>
    [HttpGet("{file}")]
    [WireFile]
    public IActionResult FontFile(string file)
    {
        PlotterDemo.Assets.FontFile font = library.GetFont(file);
        if (font == null) return new ApiProblemResult(ApiProblems.NotFound("There is no font named '" + file + "'. The fonts are: " + string.Join(", ", library.FontNames) + "."));
        Response.Headers.CacheControl = FontCacheControl;
        return File(font.Bytes, font.ContentType, null, new EntityTagHeaderValue(font.ETag));
    }
}
```

Generated:

```rust
// Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/generated/api.rs
/// `PlotterDemo.Api.Controllers.FontsController`
pub mod fonts {
    use super::*;

    /// The address of `GET /api/fonts/{file}` (open to everyone), a file for the browser to fetch.
    pub fn font_file_url(file: &str) -> String {
        format!("/api/fonts/{}", encode(file))
    }

    /// `GET /api/fonts/{file}` (open to everyone), the file read as bytes.
    pub async fn font_file_bytes(file: &str) -> ApiResult<Vec<u8>> {
        client::send_bytes(Method::GET, &format!("/api/fonts/{}", encode(file)), None, Auth::Public).await
    }

    /// `GET /api/fonts/{file}` (open to everyone), the file's body in pieces as they arrive.
    pub async fn font_file_stream(file: &str) -> ApiResult<client::ByteStream> {
        client::send_stream(Method::GET, &format!("/api/fonts/{}", encode(file)), None, Auth::Public).await
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/fonts.rs
use crate::generated::api::fonts;

/// The fonts: the backend's file name and the family name the registry knows it by, in registration order.
pub const FONT_FILES: [(&str, &str); 3] = [("roboto-regular.ttf", "Roboto"), ("roboto-bold.ttf", "Roboto Bold"), ("opensans-regular.ttf", "Open Sans")];

/// Fetches and registers the fonts.
pub async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        registry.register_font(bytes, Some(family))?;
    }
    Ok(registry)
}
```

**Watch for.**
- `_bytes` reads the whole answer into memory before it returns; for a long
  file use `_stream` or a seekable action.
- An action that answers one user's data should answer
  `Cache-Control: no-store` instead.
- With `CompressResponses = ResponseCompression.FileAnswers` (PlotterDemo,
  GraphicsDemo and the GameEngine samples set it), a `[WireFile]` answer of a
  compressible type (TTF fonts are) is compressed as it is sent; the page
  receives the original bytes.

### Keep a notices file for the fonts the backend carries

**When you want this.** The backend embeds third-party font files and serves them.
Each needs its licence beside it and an entry that says what it is, where it came
from and where its licence lies.

**The shape.** Each font family folder holds the font files and the family's own
OFL.txt. The sample's root THIRD-PARTY-NOTICES.txt has one entry per family: What,
Source, Licence (with the path of the OFL.txt), Files, Copied (from which family
repository, byte for byte). A test checks every family folder still carries its
licence file.

**Code.**

```text
# From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/THIRD-PARTY-NOTICES.txt
================================================================================
THIRD-PARTY NOTICES: the fonts of the PlotterDemo sample
================================================================================

What this file covers: the fonts the sample carries in
backend/PlotterDemo.Assets/Fonts/, which the PlotterDemo.Assets project embeds
in its assembly and the backend serves unchanged (the frontend reads and
shapes them in the browser and draws every plot's text in them). The sample is
never packed. The notices of what the frontend application compiles in (the
platform's crates and those of the WebGpu, Animation and Plotter packages) are
written by the build program into the built frontend's THIRD-PARTY-NOTICES.txt.
```

```text
# From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/THIRD-PARTY-NOTICES.txt
--------------------------------------------------------------------------------
Roboto Regular and Roboto Bold - Copyright 2011 The Roboto Project Authors
--------------------------------------------------------------------------------

  What:     the font of every plot's text: "Roboto" (regular) and "Roboto Bold"
            (weights of 600 and more: the titles), the fonts the reference
            pictures are drawn with.
  Source:   https://github.com/googlefonts/roboto-classic (as its OFL.txt
            says).
  Licence:  SIL Open Font License, Version 1.1.
            backend/PlotterDemo.Assets/Fonts/roboto/OFL.txt
  Files:    backend/PlotterDemo.Assets/Fonts/roboto/: Roboto-Regular.ttf,
            Roboto-Bold.ttf.
```

The test (see "Test an embedded asset library without a web host" in
BLUEPRINTS-Plotter-TestingPlots.md):

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Assets.Tests/FontLibraryTests.cs
    [Fact]
    public void Every_font_family_folder_carries_its_original_licence_file()
    {
        //Arrange
        string fonts = Path.Combine(SampleFolder(), "backend", "PlotterDemo.Assets", "Fonts");

        //Act
        string[] families = Directory.GetDirectories(fonts);

        //Assert
        families.Length.Should().Be(2);
        foreach (string family in families)
        {
            string licence = Path.Combine(family, "OFL.txt");
            File.Exists(licence).Should().BeTrue(licence);
            File.ReadAllText(licence).Should().Contain("SIL Open Font License, Version 1.1");
        }
    }
```

**Watch for.**
- OFL fonts are allowed in a sample and its tests, never inside a package (the
  csproj comment and the notices say so).

### Fetch large data from the backend instead of compiling it in

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs (fonts, sheets, sounds and music added from the backend per page host)

**When you want this.** Fonts, artwork, sound and large tables make a
WebAssembly file large when they are compiled in with `include_bytes!`, and
splitting cannot help with what the main file uses. Fetched from the backend,
they are downloaded only when used, compressed and cached like any served
file.

**The shape.** PlotterDemo keeps its fonts on the backend and fetches them
once at start-up with the generated `<name>_bytes` call into one registry
every plot shares; `App` provides the resource as context:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/fonts.rs
/// Fetches and registers the fonts.
pub async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        registry.register_font(bytes, Some(family))?;
    }
    Ok(registry)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/main.rs
    // The fonts, fetched once from the backend (fonts.rs) and shared by every plot.
    let fonts: Resource<Result<FontRegistry, String>> = use_resource(fonts::load_fonts);
    use_context_provider(|| fonts);
```

CardsAndDiceDemo shows both choices in one application: its one game font is
compiled in, and all of its artwork is fetched - each table's cards only when
the table is first chosen:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
//! The CardsAndDiceDemo application, served at the site root: THE FORTUNE TABLE (`game`), a small game and a
//! gallery on the CodeBrix.WebPlatform game engine with the CardsAndDice crate. Its artwork - SVG cards, dice and
//! symbols, five Ogg sounds and the catalog - comes from the backend's one file source, fetched by catalog key with
//! the generated client (`files`); a table's cards are fetched when the table is first chosen.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
/// The game's font, compiled into the frontend (Roboto, SIL Open Font License: its licence file is beside it).
const ROBOTO: &[u8] = include_bytes!("../assets/fonts/Roboto/Roboto-Regular.ttf");
```

The game asks for documents through a queue the page serves:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// Documents the game wants the page to fetch (each request a list of catalog keys).
#[derive(Clone, Default)]
pub struct Loads(Rc<RefCell<VecDeque<Vec<String>>>>);

impl Loads {
    /// Asks for keys.
    pub fn ask(&self, keys: Vec<String>) {
        if !keys.is_empty() {
            self.0.borrow_mut().push_back(keys);
        }
    }

    /// The next request.
    pub fn take(&self) -> Option<Vec<String>> {
        self.0.borrow_mut().pop_front()
    }
}
```

**Watch for.**
- A compiled-in file is downloaded by every visit, as part of the main file
  when the main file uses it. The game's comment in `game.rs` notes that the
  largest deck's artwork is fetched only when its table is chosen.
- The fetched files are compressed by the backend only if they are
  compressible types (the build's `.br` / `.gz` copies cover the built site;
  a backend file action is compressed as it is sent only under
  `CompressResponses`, off by default - AGENT-README.txt, COMPRESSION).
- Something must show while the data is not there: PlotterDemo's
  `FontsPending` component (`fonts.rs`), CardsAndDiceDemo's progress bar
  ("an action asked for before they are ready waits, with a progress bar").

## State and components

### Poll an engine into a read-out signal a few times a second

**Also seen in.** `frontend/src/pages/animation.rs` (every 100 ms)

**When you want this.** Numbers change every frame in a non-reactive engine, but
the page should re-render its read-out only a few times a second.

**The shape.** A `use_hook` spawns one loop that sleeps 250 ms (a browser timer
through `web::sleep_ms`), builds a `ReadOut` value from the engine with
`try_read` on the model, and writes the signal only when the value differs
(`readout.peek()` does not subscribe). The read-out also carries `data-`
attributes a test can read.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
/// What the read-out shows, sampled from the engine a few times a second.
#[derive(Clone, Debug, Default, PartialEq)]
struct ReadOut {
    in_view: usize,
    held: usize,
    drawn: usize,
    fps: f64,
    interval: (f64, f64),
    work: (f64, f64),
    update: (f64, f64),
    build: (f64, f64),
    render: (f64, f64),
    frames: u64,
    rescales: u64,
    y_range: (f64, f64),
    data_time: f64,
    error: Option<String>,
}

fn read_out(handles: &LiveHandles) -> ReadOut {
    let e = handles.engine.borrow();
    let (in_view, held) = e.model.try_read(|m| (LiveState::points_in_view(m), LiveState::held_points(m))).unwrap_or((0, 0));
    ReadOut {
        in_view,
        held,
        drawn: e.points_drawn,
        fps: e.frames_per_second(),
        interval: e.mean_and_worst(|c| c.interval),
        work: e.mean_and_worst(|c| c.work),
        update: e.mean_and_worst(|c| c.update),
        build: e.mean_and_worst(|c| c.build),
        render: e.mean_and_worst(|c| c.render),
        frames: e.frames,
        rescales: e.state.rescaler.rescales,
        y_range: e.state.rescaler.range,
        data_time: e.state.data_time,
        error: e.last_error.clone(),
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
    // The read-out follows the engine four times a second.
    let poll = handles.clone();
    use_hook(move || {
        spawn(async move {
            loop {
                web::sleep_ms(250.0).await;
                let now = read_out(&poll);
                if *readout.peek() != now {
                    readout.set(now);
                }
            }
        });
    });
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
        div { id: "live-readout", class: "mt-2 grid max-w-5xl grid-cols-2 gap-x-6 font-mono text-xs text-slate-700 md:grid-cols-3",
            "data-in-view": "{r.in_view}",
            "data-drawn": "{r.drawn}",
            "data-frames": "{r.frames}",
            span { "points per trace in view: {r.in_view} (held {r.held})" }
            span { "points drawn (after culling, decimation): {r.drawn}" }
            span { "frames: {r.frames}, {r.fps:.1} per second" }
            span { "frame interval: mean {r.interval.0:.2} ms, worst {r.interval.1:.2} ms" }
            span { "frame CPU: mean {r.work.0:.2} ms, worst {r.work.1:.2} ms" }
            span { "update: {r.update.0:.2} / {r.update.1:.2} ms" }
            span { "plot build: {r.build.0:.2} / {r.build.1:.2} ms" }
            span { "renderer: {r.render.0:.2} / {r.render.1:.2} ms" }
            span { "y range {r.y_range.0:.2} .. {r.y_range.1:.2} V, {r.rescales} rescales; t = {r.data_time:.3} s" }
            if let Some(error) = &r.error {
                span { class: "text-red-700", "plot error: {error}" }
            }
        }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/web.rs
/// Waits `milliseconds` (a timer; it runs while the page is hidden, at the browser's slower pace).
pub async fn sleep_ms(milliseconds: f64) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds.max(0.0) as i32);
    });
    let _ = JsFuture::from(promise).await;
}
```

**Watch for.** `try_read` returns `None` while the model is borrowed by a frame;
the read-out falls back to zeros rather than panicking.

### Drive buttons and status text from a phase enum

**When you want this.** A page with a load, a ready state, a running stream and a
failure, where buttons are enabled only in the right phase.

**The shape.** A private `Phase` enum in a signal; each button's `disabled`
compares with one phase, and the status line is a `match` on it, with the
failure carrying its message.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
/// What the page is doing.
#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Loading,
    Ready,
    Streaming,
    Failed(String),
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
    let current = phase();
    let state = match &current {
        Phase::Loading => "Fetching the history...".to_string(),
        Phase::Ready => "Ready (the stream is stopped)".to_string(),
        Phase::Streaming => "Streaming".to_string(),
        Phase::Failed(message) => message.clone(),
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
        div { class: "mt-3 flex flex-wrap items-center gap-3 text-sm",
            button { id: "station-start", class: "rounded bg-indigo-600 px-3 py-1 text-white disabled:opacity-50", disabled: current != Phase::Ready, onclick: start, "Start" }
            button { id: "station-stop", class: "rounded border border-slate-300 px-3 py-1 disabled:opacity-50", disabled: current != Phase::Streaming, onclick: stop, "Stop" }
            span { id: "station-state", class: "text-slate-700", "{state}" }
            span { id: "station-counts", class: "text-slate-600", "data-batch": "{from_batch}", "data-streamed": "{streamed}", "From the history: {from_batch}; streamed: {streamed}" }
        }
```

### Offer only rate and window choices that fit a point budget

**When you want this.** A select of sample rates and a select of windows whose
product must stay under a memory budget.

**The shape.** A `fits` closure checks `rate * window <= MAX_WINDOW_POINTS`, and
each `option` is `disabled` when it would not fit with the other select's
current value. Rates are shown as kS/s or MS/s.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
    let rate_choices: Vec<f64> = SAMPLE_RATES.to_vec();
    let window_choices: Vec<f64> = WINDOWS.to_vec();
    let fits = move |rate: f64, window: f64| (rate * window) as usize <= MAX_WINDOW_POINTS;
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
            label { class: "flex items-center gap-1", "Window"
                select { id: "live-window", class: "rounded border border-slate-300 px-1",
                    onchange: {
                        let change = change.clone();
                        move |e: FormEvent| {
                            if let Ok(v) = e.value().parse::<f64>() {
                                change(Box::new(move |s| s.window_seconds = v));
                            }
                        }
                    },
                    for window in window_choices {
                        option { value: "{window}", selected: window == s.window_seconds, disabled: !fits(s.sample_rate, window), "{window} s" }
                    }
                }
            }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
/// A sample rate as text.
fn rate_label(rate: f64) -> String {
    if rate >= 1_000_000.0 {
        format!("{} MS/s", rate / 1_000_000.0)
    } else {
        format!("{} kS/s", rate / 1000.0)
    }
}
```

## Browser interop

### Keep small browser helpers in one module of the application

**When you want this.** Several parts of the frontend need the same few browser
calls - the window, the clock, a timer, the console, an element by id - and you
want them written once, through web-sys, with no JavaScript.

**The shape.** `web.rs` wraps each in a function; `window()` expects a page. What
the platform's shared crate already offers (the query the page was opened with,
the page title) is taken from there, not written again.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/web.rs
//! Small helpers on the browser (Rust only, through web-sys and js-sys): the clock, timers to wait on, the console
//! and the page's elements. The query the page was opened with and the page's title come from the platform's shared
//! crate (`codebrix_webplatform::browser`).

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

/// The page's window.
pub fn window() -> web_sys::Window {
    web_sys::window().expect("the frontend runs in a page")
}

/// performance.now(), in milliseconds.
pub fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/web.rs
/// Writes a line to the browser's console.
pub fn console_log(text: &str) {
    web_sys::console::log_1(&JsValue::from_str(text));
}

/// The element of an id, once it is in the page.
pub fn element(id: &str) -> Option<web_sys::Element> {
    window().document()?.get_element_by_id(id)
}
```

**Watch for.**
- Before writing a helper, look in the platform's shared crate: the self-test
  takes `codebrix_webplatform::browser::opened_query_value` and `set_title` from
  there, and `main` calls `capture_opened_query` from there (see "Pick the
  self-test groups to run from the address, before the router drops the query"
  in BLUEPRINTS-Plotter-TestingPlots.md).
- Each web-sys type you use needs its feature in Cargo.toml (`Performance`,
  `Location`, `Document`, `console` ...).

### Use the plot's font files as web fonts of the page too

**When you want this.** HTML text beside a plot should use exactly the font the
plot is drawn in (a caption, a comparison strip), without relying on a system
font of the same name.

**The shape.** The same bytes the `FontRegistry` gets are handed to the
document through the FontFace API (web-sys): `FontFace::new_with_u8_array`,
`document.fonts().add`, then await `face.load()`. They are registered under
family names of their own so no installed font can stand in; Tailwind classes
name them (`font-['PlotterDemoRoboto']`). The page runs it as a
`use_resource` and shows the strip only when it succeeded.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/web_fonts.rs
//! The demo's Roboto files as WEB FONTS of the page, for the text-rendering page's browser-text strips: the same bytes
//! the plots are drawn with (fetched from the backend with the generated `font_file_bytes` call) handed to the
//! document through the FontFace API (web-sys only). They are registered under family names of their own
//! ("PlotterDemoRoboto", "PlotterDemoRobotoBold"), so that no font of the system with the same name can stand in.

use std::cell::Cell;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::generated::api::fonts;
use crate::web;

/// The font files and the family names the page's stylesheet classes name.
const WEB_FONTS: [(&str, &str); 2] = [("roboto-regular.ttf", "PlotterDemoRoboto"), ("roboto-bold.ttf", "PlotterDemoRobotoBold")];

thread_local! {
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

fn described(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// Registers the two faces with the document once and waits until the browser has read them; the reason when it
/// could not.
pub async fn register_browser_fonts() -> Result<(), String> {
    if REGISTERED.with(Cell::get) {
        return Ok(());
    }
    let document = web::window().document().ok_or("the page has no document")?;
    for (file, family) in WEB_FONTS {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("the font {file} could not be read from the backend: {}", e.message()))?;
        let face = web_sys::FontFace::new_with_u8_array(family, &bytes).map_err(|e| format!("the browser refused {file} as a font face: {}", described(e)))?;
        document.fonts().add(&face).map_err(|e| format!("the document did not take {family}: {}", described(e)))?;
        let loading = face.load().map_err(|e| format!("{family} could not be loaded: {}", described(e)))?;
        JsFuture::from(loading).await.map_err(|e| format!("{family} could not be loaded: {}", described(e)))?;
    }
    REGISTERED.with(|r| r.set(true));
    Ok(())
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs
/// One row of the grid: the default font size and the classes of the browser-text strip in that row's sizes (written
/// out whole so that the stylesheet generator finds them).
struct RowSpec {
    size: f64,
    text_class: &'static str,
    title_class: &'static str,
    subtitle_class: &'static str,
}

/// The rows: default font sizes 10, 12 and 14; the title 1.5 times and the subtitle 14/12 times the size.
const ROWS: [RowSpec; 3] = [
    RowSpec { size: 10.0, text_class: "text-[10px]", title_class: "text-[15px]", subtitle_class: "text-[11.6667px]" },
    RowSpec { size: 12.0, text_class: "text-[12px]", title_class: "text-[18px]", subtitle_class: "text-[14px]" },
    RowSpec { size: 14.0, text_class: "text-[14px]", title_class: "text-[21px]", subtitle_class: "text-[16.3333px]" },
];
```

The page starts the registration as a resource beside the plots' own fonts,
and under each row of plots shows the strip only when it succeeded:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs
    let browser_fonts = use_resource(web_fonts::register_browser_fonts);
    let fonts_state = browser_fonts.read().clone();
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs
                match &fonts_state {
                    Some(Ok(())) => rsx! {
                        div { id: strip_id(spec.size), class: "mt-1 w-[1064px] border border-slate-200 bg-white px-3 py-2 text-black leading-normal",
                            div { class: "text-[10px] text-slate-500 font-sans", "browser text, {spec.size} px, the same Roboto files:" }
                            div { class: "flex flex-wrap items-baseline gap-x-6",
                                span { class: "font-['PlotterDemoRobotoBold'] {spec.title_class}", "{TITLE}" }
                                span { class: "font-['PlotterDemoRoboto'] {spec.subtitle_class}", "{SUBTITLE}" }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{X_TITLE}" }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{Y_TITLE}" }
                                span { class: "whitespace-pre font-['PlotterDemoRoboto'] {spec.text_class}", "{TICKS}" }
                                for entry in LEGEND {
                                    span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{entry}" }
                                }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}",
                                    "e"
                                    sup { "-x/4" }
                                    " sin(2x)"
                                }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{ANNOTATION}" }
                            }
                        }
                    },
                    Some(Err(message)) => rsx! {
                        p { id: "browser-text-failed", class: "mt-1 text-xs text-amber-800", "No browser-text strip: {message}" }
                    },
                    None => rsx! {},
                }
```

**Watch for.**
- The web-sys features `FontFace` and `FontFaceSet` must be listed in the
  frontend's Cargo.toml (the sample's list does).
- Write the Tailwind classes out whole (`text-[12px]`, not built from a number)
  so the stylesheet generator finds them, as the `RowSpec` comment says.

### Let a person pick a local folder of reference pictures to compare beside the plots

**Also seen in.** `frontend/src/shell.rs` (each plot card shows the picture of its
id)

**When you want this.** A maintainer compares the live plots by eye with pictures
kept on their own machine (not in the repository, never uploaded). The browser
can read a folder the person picks; the page keeps the pictures for the visit.

**The shape.** A context holds a `Signal<BTreeMap<id, data-address>>`, provided
once in the root. The chooser is a hidden `<input type="file" multiple
directory>` inside a styled label; `onchange` takes `event.files()`, keeps the
files named `<id>.png` whose id is a registered plot, reads their bytes
(`file.read_bytes().await`), and stores `data:image/png;base64,...` addresses.
Each plot card asks `reference::picture(id)` and shows an `<img>` beside the plot
when there is one. The base64 encoder is a few lines of the application's own,
checked in the self-test against RFC 4648's test vectors.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/reference.rs
use std::collections::BTreeMap;

use dioxus::prelude::*;

/// The chosen pictures: catalogue id -> a `data:image/png;base64,...` address.
#[derive(Clone, Copy)]
pub struct ReferencePictures(pub Signal<BTreeMap<String, String>>);

/// Provides the (empty) set of pictures to the application (call once, in the application's root component).
pub fn provide() {
    use_context_provider(|| ReferencePictures(Signal::new(BTreeMap::new())));
}

/// The picture of a catalogue id, when one was chosen.
pub fn picture(id: &str) -> Option<String> {
    let pictures: ReferencePictures = use_context();
    let map = pictures.0.read();
    map.get(id).cloned()
}

/// The chooser above a gallery page: pick the folder of the reference pictures, or forget them.
#[component]
pub fn ReferenceChooser() -> Element {
    let ReferencePictures(mut pictures) = use_context();
    let mut status = use_signal(String::new);
    let count = pictures.read().len();
    let choose = move |event: FormEvent| {
        let files = event.files();
        spawn(async move {
            let mut found = BTreeMap::new();
            let mut ignored = 0usize;
            for file in files {
                let name = file.name();
                let Some(id) = name.strip_suffix(".png") else {
                    ignored += 1;
                    continue;
                };
                if crate::pages::entry(id).is_none() {
                    ignored += 1;
                    continue;
                }
                match file.read_bytes().await {
                    Ok(bytes) => {
                        found.insert(id.to_string(), format!("data:image/png;base64,{}", base64(&bytes)));
                    }
                    Err(error) => status.set(format!("{name} could not be read: {error}")),
                }
            }
            status.set(format!("{} pictures of gallery plots found ({ignored} other files left out).", found.len()));
            pictures.set(found);
        });
    };
    rsx! {
        div { id: "reference-chooser", class: "mt-3 flex flex-wrap items-center gap-3 rounded border border-slate-200 bg-slate-50 px-3 py-2 text-sm",
            span { class: "text-slate-700", "..." }
            label { class: "cursor-pointer rounded bg-indigo-600 px-3 py-1 text-white",
                "Choose their folder"
                input { id: "reference-folder", class: "hidden", r#type: "file", accept: "image/png", multiple: true, directory: true, onchange: choose }
            }
            if count > 0 {
                button {
                    id: "reference-forget",
                    class: "rounded border border-slate-300 px-3 py-1",
                    onclick: move |_| {
                        pictures.set(BTreeMap::new());
                        status.set(String::new());
                    },
                    "Hide the pictures"
                }
            }
            span { id: "reference-status", class: "text-slate-500", "{status}" }
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/reference.rs
/// Standard base64 (with padding) of `bytes`, for a data address.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18u32, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The self-test's check of [`base64`] against known encodings (RFC 4648's test vectors).
pub fn base64_matches_the_standard() -> bool {
    [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")].iter().all(|(input, want)| base64(input.as_bytes()) == *want)
}
```

The site's CSP allows `img-src 'self' data:`, which these data addresses need:

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Program.cs
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU needs nothing more: the frontend
    /// draws through the browser's WebGPU API from its own WebAssembly, with no script of its own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
```

**Watch for.**
- Nothing is sent anywhere: the files are read in the browser.
- `directory: true` on the file input lets the person choose a whole folder;
  the files below it arrive in `event.files()`.
- The pictures live only in memory for the visit; "Hide the pictures" empties
  the map.
- Data addresses in `img` need `data:` in the CSP's `img-src`.
- A self-test line that checks a small hand-written helper against a standard's
  own vectors is cheap insurance (the "reference" group).

## Deployment and size

### Write the built site's notices for the platform, WebGpu, Animation and Plotter crates

**When you want this.** The crates compiled into the WebAssembly file need their
notices served with the site; none of the platform's or the WebGpu packages'
notices cover the Plotter's.

**The shape.** After `BuildAsync`, the build program joins the notices of the four
bundles and writes them as `THIRD-PARTY-NOTICES.txt` beside the built frontend with
`PlatformFrontend.WriteBuiltFile` (with its compressed copies). The sample's own
copied files (the fonts) are listed in the sample's THIRD-PARTY-NOTICES.txt at its
root, which the build does not serve.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/build/PlotterDemo.BuildFrontend/Program.cs
    /// <summary>
    /// Builds the application into the backend project's frontend-built folder, and writes the site's notices file
    /// beside it (PlatformFrontend.WriteBuiltFile, with its compressed copies): the platform's crates and those of the
    /// WebGpu, Animation and plotter bundles are compiled into the application's WebAssembly. The demo's copied files
    /// (the Roboto and Open Sans fonts) are listed in the sample's THIRD-PARTY-NOTICES.txt.
    /// </summary>
    private static async Task BuildAsync(PlatformFrontend frontend, string root, FrontendConfiguration configuration, CancellationToken cancellationToken)
    {
        await MaterializeAsync(frontend, cancellationToken);
        var backendDirectory = Path.GetDirectoryName(BackendProject(root));
        var built = await frontend.BuildAsync(configuration, backendDirectory, cancellationToken);
        var notices = string.Join(
            "\n\n\n",
            PlatformCrates.ReadNotices(),
            WebGpuCrates.ReadNotices(),
            AnimationCrates.ReadNotices(),
            PlotterCrates.ReadNotices());
        frontend.WriteBuiltFile(backendDirectory, "THIRD-PARTY-NOTICES.txt", notices, configuration, cancellationToken);
        Console.WriteLine($"  built {built.BuiltFileCount} files into {built.BuiltApplicationDirectory}");
        foreach (var warning in built.CompilerWarnings)
        {
            Console.WriteLine("  COMPILER WARNING: " + warning);
        }
    }
```

**Watch for.**
- An application with notices of its own puts them first (AGENT-README NOTICES FOR
  A BUILT SITE shows `File.ReadAllText("THIRD-PARTY-NOTICES.txt")` before the
  four); this sample's own notices cover only files the backend embeds.
- `PlotterCrates.ReadNotices()` holds colorous' licence and its NOTICE file.
- Print the compiler's warnings the build reports (`built.CompilerWarnings`).

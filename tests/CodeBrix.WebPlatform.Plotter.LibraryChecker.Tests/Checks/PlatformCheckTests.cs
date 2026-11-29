using System;
using System.Collections.Generic;
using System.Linq;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Checks;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Platform;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Checks;

public class PlatformCheckTests
{
    private const string PlatformVersion = "1.0.300.100";

    private const string ProjectPath = "src/CodeBrix.WebPlatform.Plotter/CodeBrix.WebPlatform.Plotter.csproj";

    private const string Crate = """
        [package]
        name = "codebrix-plotter"
        version = "0.1.0"

        [dependencies]
        lewton = { version = "=0.10.2", default-features = false }

        [target.'cfg(target_arch = "wasm32")'.dependencies]
        web-sys = { version = "=0.3.107", features = [
            "AudioContext",
        ] }
        wasm-bindgen = "=0.2.130"
        """;

    private const string Set = """
        [package]
        name = "codebrix-webplatform-plotter-crates"
        version = "1.0.0"

        [dependencies]
        lewton = { version = "=0.10.2", default-features = false }

        [target.'cfg(target_arch = "wasm32")'.dependencies]
        wasm-bindgen = "=0.2.130"
        web-sys = "=0.3.107"
        """;

    private static (CrateSnapshot Ours, CrateSnapshot Platform) Snapshots(TempFolder folder)
        => (CrateSnapshot.FromDirectory(folder.Full("ours")), CrateSnapshot.FromDirectory(folder.Full("platform")));

    private static (CrateSnapshot Ours, CrateSnapshot Platform) BindingSnapshots(TempFolder folder)
    {
        folder.WriteCrate("platform", "web-sys", "0.3.107");
        folder.WriteCrate("platform", "wasm-bindgen", "0.2.130");
        folder.WriteCrate("ours", "web-sys", "0.3.107");
        folder.WriteCrate("ours", "wasm-bindgen", "0.2.130");
        folder.WriteCrate("ours", "lewton", "0.10.2");
        return Snapshots(folder);
    }

    [Fact]
    public void StrictRule_passes_when_every_shared_crate_is_identical_and_the_rest_are_new()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("platform", "js-sys", "0.3.107");
        folder.WriteCrate("platform", "windows-sys", "0.52.0");
        folder.WriteCrate("platform", "windows-sys", "0.61.2");
        folder.WriteCrate("ours", "js-sys", "0.3.107");
        folder.WriteCrate("ours", "windows-sys", "0.61.2");
        folder.WriteCrate("ours", "lewton", "0.10.2");
        var (ours, platform) = Snapshots(folder);

        //Act
        var result = PlatformCheck.StrictRule(ours, platform, PlatformVersion);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Name.Should().Contain(PlatformVersion);
        result.Notes.Single().Should().Be("3 vendored crates: 2 shared with the platform's 3 at identical content, 1 that the platform does not carry");
    }

    [Fact]
    public void StrictRule_fails_for_a_crate_at_a_version_the_platform_does_not_carry_and_names_both_versions()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("platform", "tinyvec", "1.13.3");
        folder.WriteCrate("ours", "tinyvec", "1.14.0");
        var (ours, platform) = Snapshots(folder);

        //Act
        var result = PlatformCheck.StrictRule(ours, platform, PlatformVersion, "src/X/Rust/plotter-crates");

        //Assert
        result.Passed.Should().BeFalse();
        result.Problems[0].Should().Be("tinyvec: this repository vendors version 1.14.0, but the platform's crates carry version 1.13.3");
        result.Problems.Last().Should().Contain("Re-resolve the crate set (src/X/Rust/plotter-crates) against the platform's Cargo.lock")
            .And.Contain("Core pin").And.Contain(PlatformVersion);
    }

    [Fact]
    public void StrictRule_fails_for_the_same_version_with_different_content()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("platform", "byteorder", "1.5.0");
        folder.WriteCrate("ours", "byteorder", "1.5.0", source: "pub fn changed() {}");
        var (ours, platform) = Snapshots(folder);

        //Act
        var result = PlatformCheck.StrictRule(ours, platform, PlatformVersion);

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems[0].Should().Be("byteorder 1.5.0: this repository and the platform's crates both carry it, with different content (.cargo-checksum.json differs)");
    }

    [Fact]
    public void BindingCrates_passes_when_the_crate_and_the_set_name_the_platforms_versions_and_they_are_vendored()
    {
        //Arrange
        using var folder = new TempFolder();
        var (ours, platform) = BindingSnapshots(folder);

        //Act
        var result = PlatformCheck.BindingCrates(Crate, "crate", Set, "set", ours, platform, PlatformVersion);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes[0].Should().Be("named at the platform's versions and vendored: wasm-bindgen 0.2.130, web-sys 0.3.107");
    }

    [Fact]
    public void BindingCrates_fails_for_a_version_the_platform_does_not_carry_and_names_the_platforms()
    {
        //Arrange
        using var folder = new TempFolder();
        var (ours, platform) = BindingSnapshots(folder);

        //Act
        var result = PlatformCheck.BindingCrates(Crate.Replace("wasm-bindgen = \"=0.2.130\"", "wasm-bindgen = \"=0.2.131\""), "crate", Set, "set", ours, platform, PlatformVersion);

        //Assert
        result.Problems.Single().Should().Contain("wasm-bindgen = \"=0.2.131\"").And.Contain("\"=0.2.130\"");
    }

    [Fact]
    public void BindingCrates_fails_when_the_set_does_not_name_the_crate_or_names_another_version()
    {
        //Arrange
        using var folder = new TempFolder();
        var (ours, platform) = BindingSnapshots(folder);

        //Act
        var result = PlatformCheck.BindingCrates(Crate, "crate", Set.Replace("wasm-bindgen = \"=0.2.130\"\n", string.Empty).Replace("web-sys = \"=0.3.107\"", "web-sys = \"0.3\""), "set", ours, platform, PlatformVersion);

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().Contain(p => p.StartsWith("set: names no wasm-bindgen"));
        result.Problems.Should().Contain(p => p.StartsWith("set: web-sys is named as \"0.3\""));
    }

    [Fact]
    public void BindingCrates_fails_when_a_named_binding_crate_is_not_vendored()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("platform", "web-sys", "0.3.107");
        folder.WriteCrate("platform", "wasm-bindgen", "0.2.130");
        folder.WriteCrate("ours", "web-sys", "0.3.107");
        var (ours, platform) = Snapshots(folder);

        //Act
        var result = PlatformCheck.BindingCrates(Crate, "crate", Set, "set", ours, platform, PlatformVersion);

        //Assert
        result.Problems.Single().Should().StartWith("wasm-bindgen 0.2.130 is not in the vendor folder");
    }

    [Fact]
    public void BindingCrates_notes_when_the_crate_names_none()
    {
        //Arrange
        using var folder = new TempFolder();
        var (ours, platform) = BindingSnapshots(folder);

        //Act
        var result = PlatformCheck.BindingCrates("[package]\nname = \"codebrix-plotter\"\n", "crate", Set, "set", ours, platform, PlatformVersion);

        //Assert
        result.Passed.Should().BeTrue();
        result.Notes[0].Should().Be("the first-party crate names no browser binding crate");
        result.Notes.Should().Contain("web-sys is vendored but crate does not name it");
    }

    private static string CoreProject(string version) => $"<Project><ItemGroup><PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"{version}\" /></ItemGroup></Project>";

    private static TempFolder PinnedRepository(string version)
    {
        var folder = new TempFolder();
        foreach (var project in RepositoryLayout.PackageProjectFiles)
        {
            folder.Write(project, CoreProject(version));
        }

        return folder;
    }

    [Fact]
    public void CorePin_passes_for_an_exact_pin_in_every_package_project()
    {
        //Arrange
        using var folder = PinnedRepository($"[{PlatformVersion}]");

        //Act
        var result = PlatformCheck.CorePin(new RepositoryLayout(folder.Path), PlatformVersion);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes[0].Should().Be($"1 Core references in the package projects, each to be pinned to [{PlatformVersion}]");
    }

    [Fact]
    public void CorePin_reads_a_pin_written_as_a_family_version_property()
    {
        //Arrange
        using var folder = PinnedRepository("[$(CodeBrixWebPlatformVersion)]");
        folder.Write(RepositoryLayout.FamilyVersionsRelative, $"<Project><PropertyGroup><CodeBrixWebPlatformVersion>{PlatformVersion}</CodeBrixWebPlatformVersion></PropertyGroup></Project>");

        //Act
        var result = PlatformCheck.CorePin(new RepositoryLayout(folder.Path), PlatformVersion);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }

    [Fact]
    public void CorePin_fails_for_a_loose_or_different_pin()
    {
        //Arrange
        using var folder = PinnedRepository($"[{PlatformVersion}]");
        folder.Write(ProjectPath, "<Project><ItemGroup><PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"1.0.300.100\" /><PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.299.1]\" /></ItemGroup></Project>");

        //Act
        var result = PlatformCheck.CorePin(new RepositoryLayout(folder.Path), PlatformVersion);

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems[0].Should().StartWith(ProjectPath + " references CodeBrix.WebPlatform.Core.ApacheLicenseForever as '1.0.300.100'");
        result.Problems[1].Should().Contain("'[1.0.299.1]'");
    }

    [Fact]
    public void CorePin_fails_when_a_package_project_does_not_reference_core()
    {
        //Arrange
        using var folder = PinnedRepository($"[{PlatformVersion}]");
        folder.Write(RepositoryLayout.PackageProjectFiles[0], "<Project />");

        //Act
        var result = PlatformCheck.CorePin(new RepositoryLayout(folder.Path), PlatformVersion);

        //Assert
        result.Problems.Single().Should().Contain(RepositoryLayout.PackageProjectFiles[0] + " does not reference CodeBrix.WebPlatform.Core.ApacheLicenseForever");
    }

    private static readonly IReadOnlyDictionary<string, (string Project, string Version)> FamilyExpected = new Dictionary<string, (string, string)>
    {
        ["CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever"] = (RepositoryLayout.PackageProjectFiles[0], "1.0.400.1"),
    };

    private static Dictionary<string, string> SameCores()
        => new Dictionary<string, string>
        {
            ["CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever"] = PlatformVersion,
            ["CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever"] = PlatformVersion,
        };

    private static TempFolder FamilyRepository()
    {
        var folder = new TempFolder();
        folder.Write(RepositoryLayout.FamilyVersionsRelative, "<Project><PropertyGroup><W>1.0.400.1</W></PropertyGroup></Project>");
        folder.Write(RepositoryLayout.PackageProjectFiles[0], "<Project><ItemGroup><PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[$(W)]\" /></ItemGroup></Project>");
        return folder;
    }

    [Fact]
    public void FamilyPins_passes_for_an_exact_pin_and_family_packages_built_against_the_same_core()
    {
        //Arrange
        using var folder = FamilyRepository();

        //Act
        var result = PlatformCheck.FamilyPins(new RepositoryLayout(folder.Path), FamilyExpected, SameCores(), PlatformVersion);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Should().Contain("CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever [1.0.400.1]");
    }

    [Fact]
    public void FamilyPins_fails_when_the_package_the_animation_package_builds_on_was_built_against_another_core()
    {
        //Arrange
        using var folder = FamilyRepository();
        var cores = SameCores();
        cores["CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever"] = "1.0.300.99";

        //Act
        var result = PlatformCheck.FamilyPins(new RepositoryLayout(folder.Path), FamilyExpected, cores, PlatformVersion);

        //Assert
        result.Problems.Single().Should().Contain("CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever was built against CodeBrix.WebPlatform.Core 1.0.300.99").And.Contain("must pin the SAME Core");
    }

    [Fact]
    public void FamilyPins_fails_when_the_animation_package_was_built_against_another_core_than_ours()
    {
        //Arrange
        using var folder = FamilyRepository();
        var cores = SameCores();
        cores["CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever"] = "1.0.300.98";

        //Act
        var result = PlatformCheck.FamilyPins(new RepositoryLayout(folder.Path), FamilyExpected, cores, PlatformVersion);

        //Assert
        result.Problems.Single().Should().Contain("CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever was built against CodeBrix.WebPlatform.Core 1.0.300.98");
    }

    [Fact]
    public void FamilyPins_fails_for_a_loose_pin_or_a_wrong_version()
    {
        //Arrange
        using var folder = FamilyRepository();
        folder.Write(RepositoryLayout.PackageProjectFiles[0], "<Project><ItemGroup><PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"1.0.400.1\" /><PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[1.0.399.1]\" /></ItemGroup></Project>");

        //Act
        var result = PlatformCheck.FamilyPins(new RepositoryLayout(folder.Path), FamilyExpected, SameCores(), PlatformVersion);

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().Contain(p => p.Contains("references CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever as '1.0.400.1'", StringComparison.Ordinal));
        result.Problems.Should().Contain(p => p.Contains("'[1.0.399.1]'", StringComparison.Ordinal));
    }

    [Fact]
    public void FamilyPins_fails_for_a_missing_reference()
    {
        //Arrange
        using var folder = FamilyRepository();
        folder.Write(RepositoryLayout.PackageProjectFiles[0], "<Project />");

        //Act
        var result = PlatformCheck.FamilyPins(new RepositoryLayout(folder.Path), FamilyExpected, SameCores(), PlatformVersion);

        //Assert
        result.Problems.Single().Should().Contain("does not reference CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever");
    }

    [Fact]
    public void BindingCrates_does_not_ask_a_package_that_holds_only_what_it_adds_to_vendor_the_binding_crates()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("platform", "web-sys", "0.3.107");
        var platform = CrateSnapshot.FromDirectory(folder.Full("platform"));
        var ours = CrateSnapshot.Empty("vendor");

        //Act
        var result = PlatformCheck.BindingCrates("[package]\nname = \"x\"\n\n[dependencies]\nweb-sys = \"=0.3.107\"\n", "crate", "[package]\nname = \"set\"\n", "set", ours, platform, PlatformVersion, keepsPrivateCopies: false);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }
}

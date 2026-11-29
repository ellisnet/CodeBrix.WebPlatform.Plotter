using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;
using System.Xml.Linq;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.Plotter.Tests;

public class PackageContentsChecks
{
    [Theory]
    [InlineData("icon-codebrix-128.png")]
    [InlineData("README.md")]
    [InlineData("AGENT-README.txt")]
    [InlineData("THIRD-PARTY-NOTICES.txt")]
    public void the_library_project_packs_the_root_document_at_the_package_root(string fileName)
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packed = XDocument.Load(projectFile).Descendants("None")
            .Where(e => (string)e.Attribute("Pack") == "true" && (string)e.Attribute("PackagePath") == string.Empty)
            .Select(e => Path.GetFileName(((string)e.Attribute("Include")).Replace('\\', '/')))
            .ToList();

        //Assert
        packed.Should().Contain(fileName);
        File.Exists(Path.Combine(RepositorySource.RootFolder(), fileName)).Should().BeTrue();
    }

    [Fact]
    public void the_declared_licence_is_the_licence_in_the_repository()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var expression = XDocument.Load(projectFile).Descendants("PackageLicenseExpression").Single().Value.Trim();
        var licence = File.ReadAllText(Path.Combine(RepositorySource.RootFolder(), "LICENSE"));

        //Assert
        expression.Should().Be("Apache-2.0");
        licence.Should().Contain("Apache License");
        licence.Should().Contain("Version 2.0, January 2004");
    }

    [Fact]
    public void the_package_id_carries_the_suffix_of_its_licence()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packageId = XDocument.Load(projectFile).Descendants("PackageId").Single().Value.Trim();

        //Assert
        packageId.Should().EndWith(".ApacheLicenseForever");
    }

    [Theory]
    [InlineData(@"$(_PlotterCratesArchive)", "tools/plotter-crates")]
    [InlineData(@"Rust\notices\THIRD-PARTY-NOTICES-PlotterCrates.txt", "tools/plotter-crates")]
    [InlineData(@"buildTransitive\CodeBrix.WebPlatform.Plotter.ApacheLicenseForever.targets", "buildTransitive")]
    public void the_library_project_packs_the_crates_their_notices_and_the_copy_targets(string include, string packagePath)
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packed = XDocument.Load(projectFile).Descendants("None")
            .Where(e => (string)e.Attribute("Pack") == "true")
            .Select(e => ((string)e.Attribute("Include"), ((string)e.Attribute("PackagePath")).Replace('\\', '/')))
            .ToList();

        //Assert
        packed.Should().Contain((include, packagePath));
    }

    [Fact]
    public void the_buildTransitive_targets_copy_the_packed_crates_beside_the_consuming_program_as_plotter_crates()
    {
        //Arrange
        var root = RepositorySource.RootFolder();
        Assert.SkipWhen(root == null, "The repository is not beside the test source: the targets file cannot be read.");

        //Act
        var item = XDocument.Load(Path.Combine(root, "src", "CodeBrix.WebPlatform.Plotter", "buildTransitive", "CodeBrix.WebPlatform.Plotter.ApacheLicenseForever.targets"))
            .Descendants("None").Single();

        //Assert
        ((string)item.Attribute("Include")).Should().Be(@"$(MSBuildThisFileDirectory)..\tools\plotter-crates\**\*");
        ((string)item.Attribute("Link")).Should().StartWith(@"plotter-crates\");
        ((string)item.Attribute("CopyToOutputDirectory")).Should().Be("IfDifferent", "a move to an older package must copy its older archive");
    }

    [Fact]
    public void the_library_project_pins_core_and_animation_exactly_and_references_no_project()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");
        var versions = FamilyVersions.Read(RepositorySource.RootFolder());

        //Act
        var document = XDocument.Load(projectFile);
        var packages = document.Descendants("PackageReference")
            .ToDictionary(p => (string)p.Attribute("Include"), p => FamilyVersions.Expand((string)p.Attribute("Version"), versions));

        //Assert
        packages.Keys.Should().BeEquivalentTo(new[] { "CodeBrix.WebPlatform.Core.ApacheLicenseForever", "CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever" });
        packages.Values.Should().OnlyContain(v => Regex.IsMatch(v, @"^\[1\.\d+\.\d+\.\d+\]$"));
        document.Descendants("ProjectReference").Should().BeEmpty("the library depends on packages only");
    }

    [Fact]
    public void the_library_project_references_no_asp_net()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var document = XDocument.Load(projectFile);
        var packageIds = document.Descendants("PackageReference").Select(p => (string)p.Attribute("Include")).ToList();

        //Assert
        document.Descendants("FrameworkReference").Should().BeEmpty("no ASP.NET in the Plotter library");
        document.Root.Attribute("Sdk").Value.Should().Be("Microsoft.NET.Sdk");
        packageIds.Should().NotContain(id => id.StartsWith("Microsoft.AspNetCore", StringComparison.OrdinalIgnoreCase));
    }

    [Fact]
    public void the_assembly_references_no_asp_net_assembly()
        => typeof(PlotterCrates).Assembly.GetReferencedAssemblies().Select(a => a.Name)
            .Should().NotContain(n => n.StartsWith("Microsoft.AspNetCore", StringComparison.Ordinal), "no ASP.NET in the Plotter library");

    [Fact]
    public void the_built_package_carries_the_crate_archive_its_notices_and_the_exact_pins()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.Plotter/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);

        //Act
        var entries = archive.Entries.Select(e => e.FullName).ToList();
        var nuspec = Nuspec(archive);

        //Assert
        entries.Should().Contain(new[]
        {
            "tools/plotter-crates/plotter-crates.zip",
            "tools/plotter-crates/THIRD-PARTY-NOTICES-PlotterCrates.txt",
            "buildTransitive/CodeBrix.WebPlatform.Plotter.ApacheLicenseForever.targets",
            "lib/net10.0/CodeBrix.WebPlatform.Plotter.dll",
            "lib/net10.0/CodeBrix.WebPlatform.Plotter.xml",
            "AGENT-README.txt",
            "README.md",
            "THIRD-PARTY-NOTICES.txt",
            "icon-codebrix-128.png",
        });
        entries.Should().NotContain(e => e.StartsWith("lib/", StringComparison.Ordinal) && e.EndsWith(".dll", StringComparison.Ordinal) && e != "lib/net10.0/CodeBrix.WebPlatform.Plotter.dll", "only the library's own assembly is packed");
        foreach (var id in new[] { "Core", "WebGpu\\.Animation" })
        {
            nuspec.Should().MatchRegex(@"<dependency id=""CodeBrix\.WebPlatform\." + id + @"\.ApacheLicenseForever"" version=""\[1\.\d+\.\d+\.\d+\]""");
        }

        Regex.Matches(nuspec, "<dependency ").Count.Should().Be(2, "Core and the Animation package, nothing else");
    }

    [Fact]
    public void the_built_package_pins_the_animation_package_this_build_was_built_against()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.Plotter/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);
        var nuspec = Nuspec(archive);

        //Act
        var pinned = Regex.Match(nuspec, @"<dependency id=""CodeBrix\.WebPlatform\.WebGpu\.Animation\.ApacheLicenseForever"" version=""\[([^\]]+)\]""").Groups[1].Value;

        //Assert
        pinned.Should().Be(typeof(CodeBrix.WebPlatform.WebGpu.Animation.AnimationCrates).Assembly.GetName().Version.ToString());
    }

    [Fact]
    public void the_built_package_declares_no_framework_reference_and_carries_no_asp_net()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.Plotter/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);

        //Act
        var nuspec = Nuspec(archive);

        //Assert
        nuspec.Should().NotContain("frameworkReference", "no ASP.NET in the Plotter package");
        nuspec.Should().NotContain("Microsoft.AspNetCore");
        archive.Entries.Select(e => e.FullName).Should().NotContain(e => e.Contains("Microsoft.AspNetCore", StringComparison.OrdinalIgnoreCase));
    }

    private static string Nuspec(ZipArchive archive)
    {
        using var reader = new StreamReader(archive.Entries.Single(e => e.FullName.EndsWith(".nuspec", StringComparison.Ordinal)).Open());
        return reader.ReadToEnd();
    }

    /// <summary>The most recently written .nupkg of the library in its bin folders, or null.</summary>
    private static string NewestBuiltPackage()
    {
        var projectFile = RepositorySource.LibraryProjectFile();
        var bin = projectFile == null ? null : Path.Combine(Path.GetDirectoryName(projectFile), "bin");
        return bin == null || !Directory.Exists(bin)
            ? null
            : Directory.GetFiles(bin, "CodeBrix.WebPlatform.Plotter.ApacheLicenseForever.*.nupkg", SearchOption.AllDirectories)
                .Where(f => !f.EndsWith(".snupkg", StringComparison.Ordinal))
                .OrderByDescending(File.GetLastWriteTimeUtc)
                .FirstOrDefault();
    }
}

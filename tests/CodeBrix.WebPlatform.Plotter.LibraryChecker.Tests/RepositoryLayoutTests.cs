using System.IO;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests;

public class RepositoryLayoutTests
{
    [Fact]
    public void Find_walks_up_to_the_folder_that_holds_the_solution_and_the_allowlist()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("CodeBrix.WebPlatform.Plotter.slnx", "<Solution />");
        folder.Write("tools/licensing/license-allowlist.json", "{}");
        var deep = Directory.CreateDirectory(Path.Combine(folder.Path, "tests", "x", "bin", "Debug")).FullName;

        //Act
        var fromInside = RepositoryLayout.Find(deep);
        var fromRoot = RepositoryLayout.Find(folder.Path);

        //Assert
        fromInside.Root.Should().Be(folder.Path);
        fromRoot.Root.Should().Be(folder.Path);
    }

    [Fact]
    public void Find_returns_null_when_there_is_no_repository_root()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("tools/licensing/license-allowlist.json", "{}");
        folder.Write("CodeBrix.WebPlatform.slnx", "<Solution />");

        //Assert
        RepositoryLayout.Find(folder.Path).Should().BeNull("the platform's solution file does not mark this repository");
        RepositoryLayout.Find(" ").Should().BeNull();
        RepositoryLayout.IsRoot(folder.Path).Should().BeFalse();
    }

    [Fact]
    public void the_paths_hang_off_the_root_and_nothing_is_under_samples()
    {
        //Arrange
        var layout = new RepositoryLayout(Path.Combine(Path.GetTempPath(), "repo"));
        var library = Path.Combine(layout.Root, "src", "CodeBrix.WebPlatform.Plotter");
        var rust = Path.Combine(library, "Rust");
        var package = layout.Plotter;

        //Assert
        package.Vendor.Should().Be(Path.Combine(rust, "vendor"));
        layout.Relative(package.Vendor).Should().Be("src/CodeBrix.WebPlatform.Plotter/Rust/vendor");
        package.CrateSetManifest.Should().Be(Path.Combine(rust, "plotter-crates", "Cargo.toml"));
        package.CrateSetLock.Should().Be(Path.Combine(rust, "plotter-crates", "Cargo.lock"));
        package.FirstPartyManifest.Should().Be(Path.Combine(rust, "codebrix-plotter", "Cargo.toml"));
        package.NoticesFile.Should().Be(Path.Combine(rust, "notices", "THIRD-PARTY-NOTICES-PlotterCrates.txt"));
        package.NoticesHeaderFile.Should().Be(Path.Combine(rust, "notices", "notices-header-PlotterCrates.txt"));
        package.ProjectFile.Should().Be(Path.Combine(library, "CodeBrix.WebPlatform.Plotter.csproj"));
        package.PackagePath.Should().Be("tools/plotter-crates");
        package.KeepsPrivateCopies.Should().BeFalse("the Plotter package holds only what it adds");
        layout.AllowlistFile.Should().Be(Path.Combine(layout.Root, "tools", "licensing", "license-allowlist.json"));
        layout.RootNoticesFile.Should().Be(Path.Combine(layout.Root, "THIRD-PARTY-NOTICES.txt"));
        layout.ReadmeIndexFile.Should().Be(Path.Combine(layout.Root, "README-INDEX.txt"));
        layout.FamilyVersionsFile.Should().Be(Path.Combine(library, "FamilyVersions.props"));
        foreach (var each in layout.Packages)
        {
            foreach (var path in new[] { each.Vendor, each.CrateSet, each.NoticesFile, each.FirstPartyCrate })
            {
                path.Should().NotStartWith(layout.Samples);
            }
        }
    }

    [Fact]
    public void the_plotter_package_is_the_only_package()
    {
        //Arrange
        var layout = new RepositoryLayout(Path.Combine(Path.GetTempPath(), "repo"));

        //Act
        var package = layout.Plotter;

        //Assert
        package.FirstPartyCrateName.Should().Be("codebrix-plotter");
        package.NoticesFileName.Should().Be("THIRD-PARTY-NOTICES-PlotterCrates.txt");
        layout.Packages.Should().Equal(layout.Plotter);
        RepositoryLayout.PackageProjectFiles.Should().Equal("src/CodeBrix.WebPlatform.Plotter/CodeBrix.WebPlatform.Plotter.csproj");
    }
}

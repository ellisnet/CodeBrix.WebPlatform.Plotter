using System;
using System.Linq;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Checks;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Checks;

public class FamilyCheckTests
{
    private const string Library = "src/CodeBrix.WebPlatform.Plotter/CodeBrix.WebPlatform.Plotter.csproj";

    private const string Tests = "tests/CodeBrix.WebPlatform.Plotter.Tests/CodeBrix.WebPlatform.Plotter.Tests.csproj";

    private static string Project(string references) => $"<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup>{references}</ItemGroup></Project>";

    private static TempFolder Repository()
    {
        var folder = new TempFolder();
        folder.Write(Library, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"));
        folder.Write(Tests, Project(
            "<ProjectReference Include=\"..\\..\\src\\CodeBrix.WebPlatform.Plotter\\CodeBrix.WebPlatform.Plotter.csproj\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever\" Version=\"1.0.0.1\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever\" Version=\"1.0.0.2\" />"
            + "<PackageReference Include=\"SilverAssertions.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));
        folder.Write("src/CodeBrix.WebPlatform.Plotter/Rust/codebrix-plotter/Cargo.toml", "[package]\nname = \"codebrix-plotter\"\n\n[dependencies]\ncodebrix-webplatform-types = \"=1.1.0\"\ncodebrix-webgpu = \"=1.9.0\"\ncodebrix-webgpu-animation = \"=1.10.3\"\ncolorous = \"=1.0.16\"\n");
        folder.Write("src/CodeBrix.WebPlatform.Plotter/Rust/plotter-crates/Cargo.toml", "[package]\nname = \"codebrix-webplatform-plotter-crates\"\n\n[dependencies]\ncolorous = \"=1.0.16\"\n");
        folder.WriteCrate("src/CodeBrix.WebPlatform.Plotter/Rust/vendor", "colorous", "1.0.16");
        return folder;
    }

    [Fact]
    public void Run_passes_for_projects_and_crates_that_name_only_what_their_package_depends_on()
    {
        //Arrange
        using var folder = Repository();

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().StartWith("2 project files");
    }

    [Fact]
    public void Run_fails_for_a_package_of_a_family_member_the_packages_do_not_depend_on_in_any_project()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("libs/Tool/CodeBrix.WebPlatform.Plotter.Tool.csproj", Project("<PackageReference Include=\"CodeBrix.WebPlatform.Other.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Single().Should().Contain("references the package CodeBrix.WebPlatform.Other.ApacheLicenseForever, a member of the CodeBrix.WebPlatform family this repository's packages do not depend on");
    }

    [Fact]
    public void Run_fails_for_a_library_that_references_the_webgpu_package_or_frontendbuilder()
    {
        //Arrange
        using var folder = Repository();
        folder.Write(Library, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().OnlyContain(p => p.Contains("this project references, of the CodeBrix.WebPlatform packages, only CodeBrix.WebPlatform.Core, CodeBrix.WebPlatform.WebGpu.Animation", StringComparison.Ordinal));
    }

    [Fact]
    public void Run_fails_for_a_library_that_references_a_project()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("src/CodeBrix.WebPlatform.Plotter.Extra/CodeBrix.WebPlatform.Plotter.Extra.csproj", Project(string.Empty));
        folder.Write(Library, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<ProjectReference Include=\"..\\CodeBrix.WebPlatform.Plotter.Extra\\CodeBrix.WebPlatform.Plotter.Extra.csproj\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Single().Should().Contain("references the project CodeBrix.WebPlatform.Plotter.Extra; this project references, of this repository's projects, only none");
    }

    [Fact]
    public void Run_fails_for_a_project_reference_outside_the_repository()
    {
        //Arrange
        using var folder = Repository();
        folder.Write(Tests, Project("<ProjectReference Include=\"..\\..\\..\\Elsewhere\\src\\Other\\Other.csproj\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Single().Should().Contain("outside this repository's own projects");
    }

    [Fact]
    public void Run_fails_for_a_family_crate_a_crate_may_not_name_or_any_in_the_set_or_the_vendor_folder()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("src/CodeBrix.WebPlatform.Plotter/Rust/codebrix-plotter/Cargo.toml", "[package]\nname = \"codebrix-plotter\"\n\n[dependencies]\ncodebrix-webplatform = \"=1.0.0\"\ncodebrix-webgpu-graphics = \"=1.0.0\"\n");
        folder.Write("src/CodeBrix.WebPlatform.Plotter/Rust/plotter-crates/Cargo.toml", "[dependencies]\ncodebrix-webplatform-types = \"=1.1.0\"\n");
        folder.WriteCrate("src/CodeBrix.WebPlatform.Plotter/Rust/vendor", "codebrix-other", "1.0.0");

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Should().HaveCount(4);
        result.Problems.Should().Contain(p => p.Contains("] codebrix-webplatform - of the CodeBrix.WebPlatform family's crates this crate names only", StringComparison.Ordinal));
        result.Problems.Should().Contain(p => p.Contains("] codebrix-webgpu-graphics - of the", StringComparison.Ordinal), "the Plotter does not depend on the Graphics package");
        result.Problems.Should().Contain(p => p.Contains("a crate set names no crate of the CodeBrix.WebPlatform family", StringComparison.Ordinal));
        result.Problems.Should().Contain(p => p.Contains("codebrix-other-1.0.0: a crate of the CodeBrix.WebPlatform family is vendored", StringComparison.Ordinal));
    }

    [Fact]
    public void Run_does_not_read_the_samples()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("samples/Demo/Demo.csproj", Project("<PackageReference Include=\"CodeBrix.WebPlatform.Other.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }
}

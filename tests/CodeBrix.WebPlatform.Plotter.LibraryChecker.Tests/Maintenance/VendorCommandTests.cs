using System;
using System.IO;
using System.Linq;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Maintenance;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Platform;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests.Maintenance;

public class VendorCommandTests
{
    [Fact]
    public void Target_of_plotter_holds_only_what_it_adds_with_the_platform_webgpu_and_animation_as_masters()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        var target = new VendorCommand(layout, null).Target("plotter");

        //Assert
        target.CrateSet.Should().Be(layout.Plotter.CrateSet);
        target.Vendor.Should().Be(layout.Plotter.Vendor);
        target.KeepsPrivateCopies.Should().BeFalse("the package holds only what no upstream package provides");
        target.Masters.Sources.Select(s => s.Label).Should().Equal(PlatformRelease.MasterLabel, FamilyPackages.WebGpu.Label, FamilyPackages.Animation.Label);
        target.Masters.Sources[0].Location.Should().Be(Path.GetFullPath(PlatformRelease.ArchivePath));
    }

    [Fact]
    public void Target_rejects_an_unknown_crate_set()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        Action act = () => new VendorCommand(layout, null).Target("no-such-set");

        //Assert
        act.Should().Throw<ArgumentException>();
    }

    [Fact]
    public void Plan_of_the_repository_takes_only_colorous_from_crates_io()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();
        var target = new VendorCommand(layout, null).Target("plotter");

        //Act
        var plan = new MasterRevendor(target, null).Plan();

        //Assert
        plan.Moving.Should().BeEmpty("the lock is resolved against the releases the tool references");
        plan.FromCratesIo.Select(p => p.Name).Should().BeEquivalentTo(new[] { "colorous" }, "no upstream package provides the colour maps");
        plan.FromMasters.Should().BeEmpty("the crate set names only what no upstream package provides");
    }
}

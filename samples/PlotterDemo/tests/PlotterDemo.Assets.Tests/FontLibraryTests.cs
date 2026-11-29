using System;
using System.Collections.Generic;
using System.IO;
using PlotterDemo.Assets;
using SilverAssertions;
using Xunit;

namespace PlotterDemo.Assets.Tests;

/// <summary>The embedded fonts, found by their file names, how they are handed out, and their licence files.</summary>
public class FontLibraryTests
{
    private static readonly FontLibrary Library = new FontLibrary();

    [Fact]
    public void FontNames_lists_every_embedded_font_file_by_its_lower_case_file_name()
    {
        //Arrange
        FontLibrary library = new FontLibrary();

        //Act
        IReadOnlyList<string> names = library.FontNames;

        //Assert
        names.Should().Equal("opensans-regular.ttf", "roboto-bold.ttf", "roboto-regular.ttf");
    }

    [Fact]
    public void GetFont_hands_out_the_embedded_truetype_files_by_name_in_any_case()
    {
        //Arrange
        FontFile regular = Library.GetFont("roboto-regular.ttf");

        //Act
        FontFile bold = Library.GetFont("Roboto-Bold.ttf");
        FontFile openSans = Library.GetFont("OpenSans-Regular.ttf");

        //Assert
        regular.Name.Should().Be("roboto-regular.ttf");
        regular.Length.Should().Be(159108);
        regular.ContentType.Should().Be(FontLibrary.TrueTypeContentType);
        bold.Name.Should().Be("roboto-bold.ttf");
        bold.Length.Should().Be(159900);
        openSans.Length.Should().Be(130832);
        // A TrueType file starts with the sfnt version 0x00010000.
        BitConverter.ToString(regular.Bytes, 0, 4).Should().Be("00-01-00-00");
        BitConverter.ToString(bold.Bytes, 0, 4).Should().Be("00-01-00-00");
        BitConverter.ToString(openSans.Bytes, 0, 4).Should().Be("00-01-00-00");
    }

    [Fact]
    public void GetFont_answers_null_for_a_name_that_is_not_an_embedded_font()
    {
        //Arrange
        string[] names = { "no-such-font.ttf", "OFL.txt", "roboto-regular", "../roboto/Roboto-Regular.ttf", null };

        //Act
        bool any = false;
        foreach (string name in names) any |= Library.GetFont(name) != null;

        //Assert
        any.Should().BeFalse();
    }

    [Fact]
    public void GetFont_reads_a_font_once_and_hands_out_the_same_file_again()
    {
        //Arrange
        FontFile first = Library.GetFont("roboto-regular.ttf");

        //Act
        FontFile second = Library.GetFont("ROBOTO-REGULAR.TTF");

        //Assert
        second.Should().BeSameAs(first);
        first.ETag.Should().StartWith("\"").And.EndWith("\"");
        first.ETag.Length.Should().Be(66);
    }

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

    [Fact]
    public void ContentTypeOf_knows_truetype_and_opentype_files_only()
    {
        //Arrange
        string[] paths = { "a.ttf", "b.OTF", "OFL.txt" };

        //Act
        string[] types = Array.ConvertAll(paths, FontLibrary.ContentTypeOf);

        //Assert
        types.Should().Equal(FontLibrary.TrueTypeContentType, FontLibrary.OpenTypeContentType, null);
    }

    /// <summary>The sample's folder (the one with PlotterDemo.slnx), above the test's output folder.</summary>
    private static string SampleFolder()
    {
        for (DirectoryInfo directory = new DirectoryInfo(AppContext.BaseDirectory); directory != null; directory = directory.Parent)
        {
            if (File.Exists(Path.Combine(directory.FullName, "PlotterDemo.slnx"))) return directory.FullName;
        }

        throw new InvalidOperationException("The sample's folder (the one with PlotterDemo.slnx) was not found above " + AppContext.BaseDirectory + ".");
    }
}

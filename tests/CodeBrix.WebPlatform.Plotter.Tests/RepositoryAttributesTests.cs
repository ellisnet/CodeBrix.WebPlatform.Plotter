using System;
using System.IO;
using System.Linq;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.Plotter.Tests;

public class RepositoryAttributesTests
{
    /// <summary>The rules of the repository's .gitattributes (comments and empty lines left out), each split into its words.</summary>
    private static string[][] AttributeRules()
    {
        var root = RepositorySource.RootFolder();
        Assert.SkipWhen(root == null, "The repository is not beside the test source: .gitattributes cannot be read.");
        var file = Path.Combine(root, ".gitattributes");
        File.Exists(file).Should().BeTrue("the repository declares its line endings");
        return File.ReadAllLines(file)
            .Select(line => line.Trim())
            .Where(line => line.Length > 0 && !line.StartsWith('#'))
            .Select(line => line.Split((char[])null, StringSplitOptions.RemoveEmptyEntries))
            .ToArray();
    }

    [Fact]
    public void the_gitattributes_keep_every_font_licence_file_byte_for_byte()
    {
        //Arrange
        var rules = AttributeRules();
        var root = RepositorySource.RootFolder();

        //Act
        var licenceRule = rules.FirstOrDefault(r => r.Length == 2 && r[0] == "OFL.txt");
        var licenceFiles = new[] { "tests", "samples" }
            .SelectMany(folder => Directory.EnumerateFiles(Path.Combine(root, folder), "OFL.txt", SearchOption.AllDirectories))
            .Where(path => !path.Contains($"{Path.DirectorySeparatorChar}bin{Path.DirectorySeparatorChar}") && !path.Contains($"{Path.DirectorySeparatorChar}obj{Path.DirectorySeparatorChar}"))
            .ToList();

        //Assert
        licenceRule.Should().NotBeNull("a font licence file is kept exactly as the font repositories hold it (the Roboto OFL.txt has CRLF line endings)");
        licenceRule[1].Should().Be("-text");
        licenceFiles.Should().NotBeEmpty("the tests and the sample carry their fonts with their licence files");
    }

    [Theory]
    [InlineData("*.ttf", "binary")]
    [InlineData("*.png", "binary")]
    [InlineData("src/CodeBrix.WebPlatform.Plotter/Rust/vendor/**", "-text")]
    public void the_gitattributes_never_translate_fonts_pictures_or_the_vendored_crates(string pattern, string attribute)
    {
        //Arrange
        var rules = AttributeRules();

        //Act
        var rule = rules.FirstOrDefault(r => r.Length == 2 && r[0] == pattern);

        //Assert
        rule.Should().NotBeNull($"{pattern} is declared");
        rule[1].Should().Be(attribute);
    }
}

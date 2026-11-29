using System.IO;
using System.Runtime.CompilerServices;

namespace CodeBrix.WebPlatform.Plotter.Tests;

/// <summary>
/// The root folder of this repository, found from the folder this source file was compiled from
/// (the build output may be outside the repository, with an artifacts path).
/// </summary>
internal static class RepositorySource
{
    /// <summary>The folder that holds CodeBrix.WebPlatform.Plotter.slnx, or null when the repository is not there.</summary>
    public static string RootFolder([CallerFilePath] string sourceFile = "")
    {
        for (var directory = new DirectoryInfo(Path.GetDirectoryName(sourceFile) ?? string.Empty); directory != null; directory = directory.Parent)
        {
            if (File.Exists(Path.Combine(directory.FullName, "CodeBrix.WebPlatform.Plotter.slnx")))
            {
                return directory.FullName;
            }
        }

        return null;
    }

    /// <summary>src/CodeBrix.WebPlatform.Plotter/CodeBrix.WebPlatform.Plotter.csproj, or null when the repository is not there.</summary>
    public static string LibraryProjectFile()
    {
        var root = RootFolder();
        return root == null ? null : Path.Combine(root, "src", "CodeBrix.WebPlatform.Plotter", "CodeBrix.WebPlatform.Plotter.csproj");
    }

    /// <summary>src/CodeBrix.WebPlatform.Plotter/Rust, or null when the repository is not there.</summary>
    public static string RustFolder()
    {
        var root = RootFolder();
        var rust = root == null ? null : Path.Combine(root, "src", "CodeBrix.WebPlatform.Plotter", "Rust");
        return rust != null && Directory.Exists(rust) ? rust : null;
    }
}

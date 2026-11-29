using System;
using System.Collections.Generic;
using System.IO;

namespace CodeBrix.WebPlatform.Plotter.LibraryChecker;

/// <summary>
/// The folders and files of the CodeBrix.WebPlatform.Plotter repository that the maintainer tool
/// checks, all derived from the repository root (the folder that holds
/// CodeBrix.WebPlatform.Plotter.slnx and the licence allowlist): the one crate-carrying package
/// (<see cref="Plotter"/>) with its crate set, lock, vendor folder, first-party crate and notices,
/// the family versions, the licence allowlist, the project files and the documents. Nothing under
/// <c>samples/</c> is checked.
/// </summary>
public sealed class RepositoryLayout
{
    /// <summary>The file, relative to the repository root, that marks it (with the solution).</summary>
    public const string MarkerFile = "tools/licensing/license-allowlist.json";

    /// <summary>The solution file at the repository root.</summary>
    public const string SolutionFile = "CodeBrix.WebPlatform.Plotter.slnx";

    /// <summary>The file that holds the versions of the other CodeBrix.WebPlatform packages, relative to the root.</summary>
    public const string FamilyVersionsRelative = "src/CodeBrix.WebPlatform.Plotter/FamilyVersions.props";

    /// <summary>
    /// The library projects whose assemblies ship in a package, relative to the repository root:
    /// the one packable library.
    /// </summary>
    public static readonly IReadOnlyList<string> PackageProjectFiles = new[]
    {
        "src/CodeBrix.WebPlatform.Plotter/CodeBrix.WebPlatform.Plotter.csproj",
    };

    /// <summary>
    /// Creates a layout for a known root folder.
    /// </summary>
    /// <param name="root">The repository root.</param>
    public RepositoryLayout(string root)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(root);
        Root = Path.GetFullPath(root);
        Plotter = new CratePackage(Root, "Plotter", "CodeBrix.WebPlatform.Plotter", "plotter-crates", "codebrix-plotter", "PlotterCrates", "plotter-crates", keepsPrivateCopies: false);
    }

    /// <summary>The repository root.</summary>
    public string Root { get; }

    /// <summary>
    /// The Plotter package: the crate codebrix-plotter, and a vendor folder that holds only the
    /// crates no upstream package provides.
    /// </summary>
    public CratePackage Plotter { get; }

    /// <summary>The crate-carrying packages of the repository (one).</summary>
    public IReadOnlyList<CratePackage> Packages => new[] { Plotter };

    /// <summary>The file that holds the versions of the other CodeBrix.WebPlatform packages.</summary>
    public string FamilyVersionsFile => Combine(FamilyVersionsRelative);

    /// <summary>The root notices file, packed into the package and written by hand.</summary>
    public string RootNoticesFile => Combine("THIRD-PARTY-NOTICES.txt");

    /// <summary>The map of the repository's documents.</summary>
    public string ReadmeIndexFile => Combine("README-INDEX.txt");

    /// <summary>The licence policy folder.</summary>
    public string Licensing => Combine("tools/licensing");

    /// <summary>The licence allowlist that only the repository owner edits.</summary>
    public string AllowlistFile => Combine(MarkerFile);

    /// <summary>The sample applications, which this tool does not check.</summary>
    public string Samples => Combine("samples");

    /// <summary>The library projects' folder.</summary>
    public string Src => Combine("src");

    /// <summary>The maintainer tool's folder.</summary>
    public string Libs => Combine("libs");

    /// <summary>
    /// True when a folder is the repository root.
    /// </summary>
    /// <param name="directory">The folder.</param>
    public static bool IsRoot(string directory)
        => !string.IsNullOrWhiteSpace(directory)
            && File.Exists(Path.Combine(directory, SolutionFile))
            && File.Exists(Path.Combine(directory, MarkerFile.Replace('/', Path.DirectorySeparatorChar)));

    /// <summary>
    /// Finds the repository root by walking up from <paramref name="start"/>.
    /// </summary>
    /// <param name="start">Where to start; a file path is reduced to its folder.</param>
    /// <returns>The layout, or <c>null</c> when no repository root was found.</returns>
    public static RepositoryLayout Find(string start)
    {
        if (string.IsNullOrWhiteSpace(start))
        {
            return null;
        }

        for (var directory = new DirectoryInfo(Path.GetFullPath(start)); directory != null; directory = directory.Parent)
        {
            if (IsRoot(directory.FullName))
            {
                return new RepositoryLayout(directory.FullName);
            }
        }

        return null;
    }

    /// <summary>A path below the root, relative to it with forward slashes.</summary>
    /// <param name="path">A full path.</param>
    public string Relative(string path) => Path.GetRelativePath(Root, path).Replace('\\', '/');

    /// <summary>A path below the root, from a path relative to it with forward slashes.</summary>
    /// <param name="relative">The relative path.</param>
    public string Combine(string relative) => Path.Combine(Root, relative.Replace('/', Path.DirectorySeparatorChar));
}

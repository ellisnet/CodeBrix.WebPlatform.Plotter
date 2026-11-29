using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Plotter.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.Plotter.LibraryChecker.Maintenance;

/// <summary>
/// <c>LibraryChecker revendor</c>: re-takes the vendored crates of the repository's crate set
/// (<c>plotter</c>) under THE MASTER-COPY RULE (<see cref="CrateMasters"/>): the masters are the
/// platform, then the WebGpu package, then the Animation package (the packages the Plotter package
/// depends on, directly or through another, furthest upstream first); its vendor folder holds only
/// the crates no upstream package provides. Only those come from crates.io
/// (<see cref="MasterRevendor"/> says how); with <c>--offline</c> nothing is fetched, and a set
/// that would need a crate from crates.io stops (unless the vendor folder already holds it at the
/// locked version). It is run by hand when the crate set or a family release changes, never as part
/// of a build. <c>revendor --plan</c> shows what it would take from where, without running cargo.
/// </summary>
public sealed class VendorCommand
{
    /// <summary>The names of the crate sets, in chain order.</summary>
    public static readonly IReadOnlyList<string> SetNames = new[] { "plotter" };

    private readonly RepositoryLayout _layout;
    private readonly TextWriter _output;
    private readonly IReadOnlyDictionary<string, CrateMasters> _masters;

    /// <summary>
    /// Creates the command, with the packages this tool references as the masters.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="output">Where progress lines go.</param>
    public VendorCommand(RepositoryLayout layout, TextWriter output)
        : this(layout, output, null)
    {
    }

    /// <summary>
    /// Creates the command with given masters (for tests).
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="output">Where progress lines go.</param>
    /// <param name="masters">The masters of each set by its name (<see cref="SetNames"/>); <c>null</c>
    /// reads the archives beside the tool.</param>
    internal VendorCommand(RepositoryLayout layout, TextWriter output, IReadOnlyDictionary<string, CrateMasters> masters)
    {
        ArgumentNullException.ThrowIfNull(layout);
        _layout = layout;
        _output = output ?? TextWriter.Null;
        _masters = masters;
    }

    /// <summary>The Plotter package's masters: the platform, the WebGpu package, the Animation package.</summary>
    public static CrateMasters PlotterMasters() => new CrateMasters(new[]
    {
        PlatformRelease.LoadMaster(),
        FamilyPackages.LoadMaster(FamilyPackages.WebGpu),
        FamilyPackages.LoadMaster(FamilyPackages.Animation),
    });

    /// <summary>The masters of one package's crate set.</summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    public static CrateMasters MastersOf(RepositoryLayout layout, CratePackage package)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        return PlotterMasters();
    }

    /// <summary>
    /// One crate set as a re-vendoring target: its crate set filling its vendor folder.
    /// </summary>
    /// <param name="setName">One of <see cref="SetNames"/>.</param>
    /// <exception cref="ArgumentException">The name is not a crate set's.</exception>
    public RevendorTarget Target(string setName)
    {
        var package = PackageOf(setName);
        var masters = _masters != null && _masters.TryGetValue(setName, out var given) ? given : MastersOf(_layout, package);
        return new RevendorTarget(package.Label, package.CrateSet, package.Vendor, masters, package.KeepsPrivateCopies);
    }

    /// <summary>
    /// Writes what a re-vendoring would take from where (from each set's current lock; nothing is
    /// run).
    /// </summary>
    /// <param name="setName">One of <see cref="SetNames"/>, or <c>null</c> for every set.</param>
    public void Plan(string setName = null)
    {
        foreach (var name in Selected(setName))
        {
            foreach (var line in new MasterRevendor(Target(name), _output).Plan().ToLines())
            {
                _output.WriteLine(line);
            }
        }
    }

    /// <summary>
    /// Re-vendors one crate set, or every set in chain order, and replaces each vendor folder (only the
    /// crate folders that differ) and each set's Cargo.lock (only when it differs).
    /// </summary>
    /// <param name="setName">One of <see cref="SetNames"/>, or <c>null</c> for every set.</param>
    /// <param name="update">True to let the crates no master provides move to their newest
    /// compatible versions; false (the default) keeps them at the lock's versions while they still
    /// meet the requirements.</param>
    /// <param name="offline">True to run cargo offline throughout: every crate must then come from
    /// a master.</param>
    /// <param name="cancellationToken">Stops cargo.</param>
    /// <exception cref="MaintenanceException">cargo failed, a set needs a version of a master crate
    /// its master does not carry, or (offline) a crate from crates.io.</exception>
    public async Task VendorAsync(string setName = null, bool update = false, bool offline = false, CancellationToken cancellationToken = default)
    {
        foreach (var name in Selected(setName))
        {
            var target = Target(name);
            _output.WriteLine($"Re-vendoring the {target.Label} crate set: the masters are {target.Masters.Describe()}; {(offline ? "offline - every crate must come from a master" : "only crates no upstream package provides come from crates.io")} ...");
            var report = await new MasterRevendor(target, _output).RunAsync(update, offline, cancellationToken).ConfigureAwait(false);
            foreach (var line in report.ToLines())
            {
                _output.WriteLine(line);
            }
        }

        _output.WriteLine("Now run `LibraryChecker` (every check), read the licence files of every crate new to a set,");
        _output.WriteLine("regenerate the notices (`LibraryChecker notices --write`) and rebuild the solution.");
    }

    private IEnumerable<string> Selected(string setName)
    {
        if (setName == null)
        {
            return SetNames;
        }

        PackageOf(setName);
        return new[] { setName };
    }

    private CratePackage PackageOf(string setName)
        => setName switch
        {
            "plotter" => _layout.Plotter,
            _ => throw new ArgumentException($"Unknown crate set '{setName}'. Use one of: {string.Join(", ", SetNames)}.", nameof(setName)),
        };
}

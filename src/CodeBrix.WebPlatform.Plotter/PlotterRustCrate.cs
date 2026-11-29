namespace CodeBrix.WebPlatform.Plotter;

/// <summary>
/// The names of the Rust crate of the CodeBrix.WebPlatform.Plotter package,
/// <c>codebrix-plotter</c>: the name a frontend's <c>Cargo.toml</c> uses for it and the name Rust
/// source uses for it.
/// </summary>
public static class PlotterRustCrate
{
    /// <summary>The crate's name, as a frontend's <c>Cargo.toml</c> names it.</summary>
    public const string CrateName = "codebrix-plotter";

    /// <summary>The crate's name in Rust source (<c>use codebrix_plotter::...</c>).</summary>
    public const string RustName = "codebrix_plotter";
}

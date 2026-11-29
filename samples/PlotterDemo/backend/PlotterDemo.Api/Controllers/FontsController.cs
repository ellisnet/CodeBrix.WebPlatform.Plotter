using CodeBrix.WebPlatform.Backend.Problems;
using CodeBrix.WebPlatform.Core.Mapping;
using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.Mvc;
using Microsoft.Net.Http.Headers;
using PlotterDemo.Assets;

namespace PlotterDemo.Api.Controllers;

/// <summary>
/// The fonts of the frontend (PlotterDemo.Assets): every embedded TrueType or OpenType file, served unchanged by its file
/// name in lower case (api/fonts/roboto-regular.ttf, api/fonts/roboto-bold.ttf, api/fonts/opensans-regular.ttf), which
/// the frontend fetches with the generated <c>font_file_bytes</c> function and registers in the plots' font registry.
/// The frontend chooses which fonts it asks for; adding a font to the sample is adding its file to
/// PlotterDemo.Assets/Fonts/.
/// </summary>
[ApiController]
[AllowAnonymous]
[Route("api/fonts")]
public sealed class FontsController : ControllerBase
{
    /// <summary>How long a browser may keep a font without asking again (the files never change while the backend runs).</summary>
    public const string FontCacheControl = "public, max-age=3600";

    private readonly FontLibrary library;

    /// <summary>Creates the controller.</summary>
    /// <param name="library">The font library (one for the backend).</param>
    public FontsController(FontLibrary library)
    {
        this.library = library;
    }

    /// <summary>A font file by its name (its file name, such as "roboto-regular.ttf").</summary>
    /// <param name="file">The font's file name.</param>
    /// <returns>The file (font/ttf or font/otf), 304 when the caller's copy is current, or 404 with the standard problem body.</returns>
    [HttpGet("{file}")]
    [WireFile]
    public IActionResult FontFile(string file)
    {
        PlotterDemo.Assets.FontFile font = library.GetFont(file);
        if (font == null) return new ApiProblemResult(ApiProblems.NotFound("There is no font named '" + file + "'. The fonts are: " + string.Join(", ", library.FontNames) + "."));
        Response.Headers.CacheControl = FontCacheControl;
        return File(font.Bytes, font.ContentType, null, new EntityTagHeaderValue(font.ETag));
    }
}

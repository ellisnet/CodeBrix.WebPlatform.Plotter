using CodeBrix.WebPlatform.Backend;
using System;
using CodeBrix.WebPlatform.Core.Mapping;
using Microsoft.AspNetCore.Builder;
using Microsoft.Extensions.DependencyInjection;
using PlotterDemo.Api.Hubs;
using PlotterDemo.Assets;
using PlotterDemo.Station;

namespace PlotterDemo.Api;

/// <summary>
/// The one backend of the PlotterDemo sample: the host of its frontend application (built into frontend-built/, served
/// at the site root), of the fonts the frontend draws its plots with (api/fonts) and of a simulated weather station
/// (PlotterDemo.Station): its history by a request (api/station/history) and its live readings by a SignalR stream
/// (/api/hubs/station). Nothing here knows about plots: a plot is the frontend's business, and the data for one travels
/// as the application's own types like any data.
/// </summary>
public partial class Program
{
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU needs nothing more: the frontend
    /// draws through the browser's WebGPU API from its own WebAssembly, with no script of its own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

    /// <summary>Starts the backend.</summary>
    /// <param name="args">Command-line arguments.</param>
    public static void Main(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        builder.Services.AddControllers();
        // The fonts of the frontend (TrueType files, served unchanged).
        builder.Services.AddSingleton<FontLibrary>();
        // The simulated weather station (it keeps no state) and the clock its live stream waits on.
        builder.Services.AddSingleton<WeatherStation>();
        builder.Services.AddSingleton(TimeProvider.System);
        // SignalR, for the station's live readings (StationHub).
        builder.Services.AddSignalR();
        // The platform's backend library, first call. Fonts ([WireFile] answers) are public files that hold no user's
        // data, so they are compressed as they are sent.
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, and the frontend application (no name: it is
        // served at the site root, every path the backend's API does not answer going to its index.html).
        app.UsePlatformBackend();
        // The controllers (FontsController: api/fonts; StationController: api/station) and the hub (StationHub, below
        // /api/hubs, where the platform checks the Origin of every hub request).
        app.UseRouting();
        app.MapControllers();
        app.MapHub<StationHub>(WireHubAttribute.GetPath(typeof(StationHub)));
        app.Run();
    }
}

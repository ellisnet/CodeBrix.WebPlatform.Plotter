using CodeBrix.WebPlatform.Backend.Problems;
using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Mvc;
using PlotterDemo.Station;

namespace PlotterDemo.Api.Controllers;

/// <summary>
/// The weather station's history (api/station): a batch of its readings as the application's own wire types
/// (<see cref="ReadingBatch"/>, <see cref="SensorReading"/>). The frontend fetches it with the generated
/// <c>station::history</c> function; the live readings that follow come over the station hub
/// (<see cref="Hubs.StationHub"/>). Nothing here knows about plots: the frontend decides what to draw from the data.
/// </summary>
[ApiController]
[AllowAnonymous]
[Route("api/station")]
public sealed class StationController : ControllerBase
{
    private readonly WeatherStation station;

    /// <summary>Creates the controller.</summary>
    /// <param name="station">The station (one for the backend).</param>
    public StationController(WeatherStation station)
    {
        this.station = station;
    }

    /// <summary>The station's first <paramref name="count"/> readings, oldest first.</summary>
    /// <param name="count">How many readings (1 to 10000).</param>
    /// <returns>The batch, or 400 with the standard problem body when the count is out of range.</returns>
    [HttpGet("history")]
    [ProducesResponseType(typeof(ReadingBatch), StatusCodes.Status200OK)]
    public IActionResult History([FromQuery] int count)
    {
        if (count < 1 || count > WeatherStation.MaximumBatchSize)
        {
            return new ApiProblemResult(ApiProblems.Validation("count", "The count must be from 1 to " + WeatherStation.MaximumBatchSize + "."));
        }

        return Ok(station.History(count));
    }
}

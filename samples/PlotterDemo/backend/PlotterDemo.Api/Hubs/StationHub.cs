using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.Mapping;
using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.SignalR;
using PlotterDemo.Station;

namespace PlotterDemo.Api.Hubs;

/// <summary>
/// The weather station's live readings (/api/hubs/station): the frontend asks for the stream from a reading number on
/// (the one after the last reading it has) and receives one <see cref="SensorReading"/> every
/// <see cref="WeatherStation.IntervalMilliseconds"/> milliseconds until it drops the stream (which cancels it here).
/// The frontend calls it with the generated <c>StationHub::live</c> function. Nothing here knows about plots.
/// </summary>
[WireHub("/api/hubs/station")]
[AllowAnonymous]
[WireRequired]
public sealed class StationHub : Hub<IStationClient>
{
    private readonly WeatherStation station;
    private readonly TimeProvider time;

    /// <summary>Creates the hub.</summary>
    /// <param name="station">The station (one for the backend).</param>
    /// <param name="time">The clock the stream waits on.</param>
    public StationHub(WeatherStation station, TimeProvider time)
    {
        this.station = station;
        this.time = time;
    }

    /// <summary>The station's readings from number <paramref name="fromSequence"/> on, one each interval, without end.</summary>
    /// <param name="fromSequence">The first reading's number (0 or more).</param>
    /// <param name="cancellationToken">Cancelled when the frontend drops the stream.</param>
    /// <returns>The readings, as they are taken.</returns>
    /// <exception cref="HubException"><paramref name="fromSequence"/> is negative.</exception>
    public IAsyncEnumerable<SensorReading> Live(long fromSequence, CancellationToken cancellationToken)
    {
        if (fromSequence < 0)
        {
            throw new HubException("The first reading's number must be 0 or more.");
        }

        return Readings(fromSequence, cancellationToken);
    }

    private async IAsyncEnumerable<SensorReading> Readings(long fromSequence, [EnumeratorCancellation] CancellationToken cancellationToken)
    {
        for (long n = fromSequence; !cancellationToken.IsCancellationRequested; n++)
        {
            await Task.Delay(TimeSpan.FromMilliseconds(WeatherStation.IntervalMilliseconds), time, cancellationToken);
            yield return station.Reading(n);
        }
    }
}

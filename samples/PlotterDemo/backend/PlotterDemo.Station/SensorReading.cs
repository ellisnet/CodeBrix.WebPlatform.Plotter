using System;
using CodeBrix.WebPlatform.Core.Mapping;

namespace PlotterDemo.Station;

/// <summary>
/// One reading of the weather station: when it was taken and what the sensors measured. A wire type of the
/// application's own (the frontend's generated client has a struct of the same shape); nothing in it knows about
/// plots - the frontend decides what to draw from it.
/// </summary>
[WireRequired]
public sealed class SensorReading
{
    /// <summary>The reading's number: 0 for the station's first reading, one more for each reading after it.</summary>
    public long Sequence { get; set; }

    /// <summary>When the reading was taken (UTC; on the wire an ISO 8601 / RFC 3339 text).</summary>
    public DateTimeOffset TakenAt { get; set; }

    /// <summary>The air temperature, in degrees Celsius.</summary>
    public double TemperatureCelsius { get; set; }

    /// <summary>The relative humidity, in percent.</summary>
    public double HumidityPercent { get; set; }

    /// <summary>The dew point, in degrees Celsius (from the temperature and the humidity).</summary>
    public double DewPointCelsius { get; set; }
}

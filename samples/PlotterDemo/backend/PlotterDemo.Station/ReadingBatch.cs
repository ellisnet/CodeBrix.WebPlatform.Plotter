using System.Collections.Generic;
using CodeBrix.WebPlatform.Core.Mapping;

namespace PlotterDemo.Station;

/// <summary>
/// A batch of the weather station's readings, oldest first, with what a client needs to follow on from it: the
/// station's name and the time between two readings.
/// </summary>
[WireRequired]
public sealed class ReadingBatch
{
    /// <summary>The station's name.</summary>
    public string StationName { get; set; }

    /// <summary>The time between two readings, in milliseconds.</summary>
    public int IntervalMilliseconds { get; set; }

    /// <summary>The readings, oldest first; the next one the station takes is the last one's sequence plus one.</summary>
    public IReadOnlyList<SensorReading> Readings { get; set; } = [];
}

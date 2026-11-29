using System;
using System.Collections.Generic;

namespace PlotterDemo.Station;

/// <summary>
/// The sample's simulated weather station. It has no sensors: reading number n is a fixed function of n (slow and
/// quick waves plus a little pseudo-random noise that also depends on n alone), taken at <see cref="Start"/> plus n
/// times <see cref="IntervalMilliseconds"/>. So every run, every client and every test sees the same readings, and a
/// client that has readings up to n asks for the stream from n + 1. Thread-safe (it keeps no state).
/// </summary>
public sealed class WeatherStation
{
    /// <summary>The station's name.</summary>
    public const string Name = "Harbour weather station (simulated)";

    /// <summary>The time between two readings, in milliseconds (four readings a second).</summary>
    public const int IntervalMilliseconds = 250;

    /// <summary>The most readings one batch holds.</summary>
    public const int MaximumBatchSize = 10000;

    /// <summary>When reading 0 was taken: 2026-11-01 00:00:00 UTC.</summary>
    public static readonly DateTimeOffset Start = new DateTimeOffset(2026, 11, 1, 0, 0, 0, TimeSpan.Zero);

    /// <summary>Reading number <paramref name="sequence"/>.</summary>
    /// <param name="sequence">The reading's number (0 or more).</param>
    /// <returns>The reading.</returns>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="sequence"/> is negative.</exception>
    public SensorReading Reading(long sequence)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(sequence);
        double seconds = sequence * (IntervalMilliseconds / 1000.0);
        double temperature = 12 + (3 * Math.Sin(2 * Math.PI * seconds / 90)) + (0.8 * Math.Sin(2 * Math.PI * seconds / 13)) + (0.25 * Noise(sequence, 1));
        double humidity = Math.Clamp(72 - (10 * Math.Sin((2 * Math.PI * seconds / 90) + 0.5)) + (1.5 * Noise(sequence, 2)), 1, 100);
        return new SensorReading
        {
            Sequence = sequence,
            TakenAt = Start.AddMilliseconds(sequence * (double)IntervalMilliseconds),
            TemperatureCelsius = Math.Round(temperature, 2),
            HumidityPercent = Math.Round(humidity, 2),
            DewPointCelsius = Math.Round(DewPoint(temperature, humidity), 2),
        };
    }

    /// <summary>The readings <paramref name="first"/> to <paramref name="first"/> + <paramref name="count"/> - 1, oldest first.</summary>
    /// <param name="first">The first reading's number (0 or more).</param>
    /// <param name="count">How many (0 to <see cref="MaximumBatchSize"/>).</param>
    /// <returns>The readings.</returns>
    /// <exception cref="ArgumentOutOfRangeException">An argument is out of its range.</exception>
    public IReadOnlyList<SensorReading> Readings(long first, int count)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(first);
        ArgumentOutOfRangeException.ThrowIfNegative(count);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(count, MaximumBatchSize);
        var readings = new List<SensorReading>(count);
        for (long n = first; n < first + count; n++)
        {
            readings.Add(Reading(n));
        }

        return readings;
    }

    /// <summary>A batch of the station's first <paramref name="count"/> readings (its history), with its name and interval.</summary>
    /// <param name="count">How many readings (0 to <see cref="MaximumBatchSize"/>).</param>
    /// <returns>The batch.</returns>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="count"/> is out of its range.</exception>
    public ReadingBatch History(int count) => new ReadingBatch
    {
        StationName = Name,
        IntervalMilliseconds = IntervalMilliseconds,
        Readings = Readings(0, count),
    };

    /// <summary>The dew point (Magnus formula) of a temperature in degrees Celsius and a relative humidity in percent.</summary>
    internal static double DewPoint(double temperatureCelsius, double humidityPercent)
    {
        const double a = 17.62;
        const double b = 243.12;
        double gamma = Math.Log(humidityPercent / 100) + (a * temperatureCelsius / (b + temperatureCelsius));
        return b * gamma / (a - gamma);
    }

    /// <summary>A pseudo-random value in [-1, 1) that depends only on the reading's number and a channel (SplitMix64).</summary>
    internal static double Noise(long sequence, int channel)
    {
        unchecked
        {
            ulong z = ((ulong)sequence * 0x9E3779B97F4A7C15UL) + ((ulong)channel * 0xBF58476D1CE4E5B9UL) + 0x94D049BB133111EBUL;
            z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
            z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
            z ^= z >> 31;
            return ((z >> 11) / (double)(1UL << 53) * 2) - 1;
        }
    }
}

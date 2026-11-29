using System;
using System.Collections.Generic;
using System.Linq;
using PlotterDemo.Station;
using SilverAssertions;
using Xunit;

namespace PlotterDemo.Station.Tests;

/// <summary>The simulated weather station: its readings are a fixed function of their number, in plausible ranges.</summary>
public class WeatherStationTests
{
    private static readonly WeatherStation Station = new WeatherStation();

    [Fact]
    public void Reading_is_the_same_for_the_same_number_every_time()
    {
        //Arrange
        WeatherStation other = new WeatherStation();

        //Act
        SensorReading first = Station.Reading(1234);
        SensorReading second = other.Reading(1234);

        //Assert
        second.Sequence.Should().Be(first.Sequence);
        second.TakenAt.Should().Be(first.TakenAt);
        second.TemperatureCelsius.Should().Be(first.TemperatureCelsius);
        second.HumidityPercent.Should().Be(first.HumidityPercent);
        second.DewPointCelsius.Should().Be(first.DewPointCelsius);
    }

    [Fact]
    public void Reading_is_taken_at_the_start_plus_its_number_of_intervals()
    {
        //Arrange
        const long sequence = 4 * 60 * 60;

        //Act
        SensorReading reading = Station.Reading(sequence);

        //Assert
        reading.Sequence.Should().Be(sequence);
        reading.TakenAt.Should().Be(new DateTimeOffset(2026, 11, 1, 1, 0, 0, TimeSpan.Zero));
        reading.TakenAt.Offset.Should().Be(TimeSpan.Zero);
        Station.Reading(0).TakenAt.Should().Be(WeatherStation.Start);
    }

    [Fact]
    public void Readings_stay_in_plausible_ranges_and_the_dew_point_is_below_the_temperature()
    {
        //Arrange
        IReadOnlyList<SensorReading> readings = Station.Readings(0, 2000);

        //Act
        double lowest = readings.Min(r => r.TemperatureCelsius);
        double highest = readings.Max(r => r.TemperatureCelsius);

        //Assert
        lowest.Should().BeGreaterThan(7.5);
        highest.Should().BeLessThan(16.5);
        readings.All(r => r.HumidityPercent > 55 && r.HumidityPercent <= 100).Should().BeTrue();
        readings.All(r => r.DewPointCelsius <= r.TemperatureCelsius).Should().BeTrue();
    }

    [Fact]
    public void Readings_follow_on_without_a_gap_and_History_starts_at_reading_zero()
    {
        //Arrange
        ReadingBatch batch = Station.History(240);

        //Act
        IReadOnlyList<SensorReading> next = Station.Readings(240, 3);

        //Assert
        batch.StationName.Should().Be(WeatherStation.Name);
        batch.IntervalMilliseconds.Should().Be(250);
        batch.Readings.Count.Should().Be(240);
        batch.Readings.Select(r => r.Sequence).Should().Equal(Enumerable.Range(0, 240).Select(i => (long)i));
        next.Select(r => r.Sequence).Should().Equal(240L, 241L, 242L);
        (next[0].TakenAt - batch.Readings[239].TakenAt).Should().Be(TimeSpan.FromMilliseconds(250));
    }

    [Fact]
    public void Readings_refuses_a_negative_start_or_an_oversized_count()
    {
        //Arrange
        Action negative = () => Station.Readings(-1, 1);

        //Act
        Action oversized = () => Station.Readings(0, WeatherStation.MaximumBatchSize + 1);

        //Assert
        negative.Should().Throw<ArgumentOutOfRangeException>();
        oversized.Should().Throw<ArgumentOutOfRangeException>();
    }

    [Fact]
    public void DewPoint_follows_the_Magnus_formula()
    {
        //Arrange
        const double saturated = 100;

        //Act
        double atSaturation = WeatherStation.DewPoint(20, saturated);
        double atHalf = WeatherStation.DewPoint(20, 50);

        //Assert
        atSaturation.Should().BeApproximately(20, 1e-9);
        atHalf.Should().BeApproximately(9.26, 0.01);
    }

    [Fact]
    public void Noise_is_spread_over_minus_one_to_one()
    {
        //Arrange
        IEnumerable<double> values = Enumerable.Range(0, 10000).Select(i => WeatherStation.Noise(i, 1));

        //Act
        List<double> list = values.ToList();

        //Assert
        list.All(v => v >= -1 && v < 1).Should().BeTrue();
        list.Average().Should().BeApproximately(0, 0.05);
        list.Min().Should().BeLessThan(-0.95);
        list.Max().Should().BeGreaterThan(0.95);
    }
}

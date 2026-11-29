using CodeBrix.WebPlatform.Core.Mapping;

namespace PlotterDemo.Api.Hubs;

/// <summary>What the station hub sends by itself: nothing. The readings come back as a stream the frontend asks for.</summary>
[WireRequired]
public interface IStationClient
{
}

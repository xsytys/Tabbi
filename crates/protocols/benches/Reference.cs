// Test-only adapter compiled in memory with the pinned OTD C# implementations.
using System;
using System.Diagnostics;
using OpenTabletDriver.Plugin.Tablet;

public static class TabbiReference
{
    public static void Measure(IReportParser<IDeviceReport> parser, byte[] packet, int batch, int count)
    {
        if (batch is not (1 or 128) || count is < 1 or > 100000)
            throw new ArgumentOutOfRangeException();
        var ticks = new long[count];
        for (int i = 0; i < 65536; i++)
            _ = parser.Parse(packet);
        uint checksum = 0;
        for (int i = 0; i < count; i++)
        {
            long start = Stopwatch.GetTimestamp();
            for (int j = 0; j < batch; j++)
            {
                packet[2]++;
                var p = (ITabletReport)parser.Parse(packet)!;
                checksum += (uint)p.Position.X + p.Pressure;
            }
            ticks[i] = Stopwatch.GetTimestamp() - start;
        }
        Console.WriteLine($"{checksum} {Stopwatch.Frequency} {string.Join(' ', ticks)}");
    }
}

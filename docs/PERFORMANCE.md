# Tabbi 1.0.1-beta.2 · Windows x64

Twelve paired runs on one Windows 10 machine, alternating the previous local candidate (891bc4e) and the revised reader (80f0781). The benchmark uses a memory sink. Each case processes 1,048,576 reports in batches of 128. Times are nanoseconds per report, with medians across all twelve runs. The p99 value describes batch averages. It is not input-to-screen latency.

| Case | Mean before → after | p50 before → after | p99 before → after |
| --- | ---: | ---: | ---: |
| Absolute | 57.76 → 57.75 | 57.03 → 57.03 | 65.62 → 72.66 |
| osu! | 55.60 → 55.55 | 55.08 → 55.47 | 66.41 → 63.67 |
| Rotated | 57.67 → 58.05 | 57.03 → 57.03 | 66.80 → 76.95 |
| Filter chain | 89.44 → 89.96 | 88.28 → 89.06 | 106.64 → 102.73 |
| Native plugin | 88.70 → 89.31 | 88.28 → 88.28 | 101.17 → 102.73 |

All five cases had zero measured steady-state allocations and matching output counts and checksums. The medians are close. Tail results vary in both directions, including higher rotated p99. The initial five pairs showed higher rotated p99. In the next seven pairs that percentile was 78.91 ns in both builds. A separate 180-second synthetic osu! soak processed 3,185,614,848 reports with matching checksums and zero measured loop allocations. These samples do not establish an overall speedup or a bound on hardware jitter. Reproduce with `cargo bench --locked -p tabbi --bench input`.

## Historical measurements

The following records refer to older releases and test configurations. They are retained for comparison only.

# Tabbi 0.5.0 · Windows x64

Windows 10 19045. Five paired release runs, alternating order, isolated executables and identical SHA-256-approved HawkuFilters 0.3.1.0. Each run checked 2,048 synchronous packets and 32 timer-driven packets. The revised host batches pipe reads and replies and avoids resetting and signaling an event for synchronous DLLs. Returned fields include pen switches, tilt and eraser. The Rust transform retains fractional input.

| Median of per-run percentiles | 0.4.0 | 0.5.0 |
|---|---:|---:|
| NoiseReduction p50 | 30.8 µs | 21.7 µs |
| NoiseReduction p95 | 40.6 µs | 29.8 µs |
| Smoothing 500 Hz p50 | 2.0123 ms | 2.0067 ms |
| Smoothing 500 Hz p95 | 2.5338 ms | 2.5233 ms |

These are request-response times in the memory harness. End-to-end tablet latency remains unmeasured. Three paired rounds from scripts/compare.ps1 with identical coordinate digests and zero native worker allocations gave osu! p50 53.12 → 53.91 ns/report at idle and 55.47 → 55.47 ns/report under eight CPU workers. Loaded p95 moved from 87.50 to 80.47 ns/report. Results vary with CPU scheduling.

On the initial 0.5 branch the AVX2 variant recorded 53.91 vs 53.12 ns/report at idle, full LTO 54.69 vs 53.12. Loaded results varied by run. The release keeps ordinary x86-64 code generation and ThinLTO. Stable Windows GNU returned E0463 for profiler_builtins during instrumentation. No PGO result is available. There is no demonstrated gain from an extra native-language boundary.

## 0.4.0 history

Synthetic CTL-472, in-memory mouse sink, Windows 10 19045. Three paired rounds versus 0.3.1, 128-report batches. An initial combined path regressed from 53.44 to 59.08 ns/report in the osu! preset. Specializing the reader at startup removed the host checks on the native path.

| Median of run means, ns/report | 0.3.1 | 0.4.0 |
|---|---:|---:|
| Absolute, idle | 54.88 | 54.43 |
| osu!, idle | 53.30 | 53.20 |
| Absolute, eight load threads | 61.74 | 59.10 |
| osu!, eight load threads | 74.65 | 60.38 |

All motion checksums matched, zero worker allocations in timed native loops. The idle osu! batch p99 increased from 57.81 to 66.41 ns, p99.9 decreased from 90.62 to 83.59 ns. Tail variability and scheduling prevent a general claim of lower jitter. The optional probe also times parser, mapping, managed IPC and the rest of the output path.

Original HawkuFilters 0.3.1.0, x64 published managed service and Rust test client on this PC. Synchronous NoiseReduction round-trip p50 35.4 µs, p95 46.4 µs over 2048 reports. At a requested 500 Hz the generic timer gave a 15.28 ms median and 31/32 replies. The [Windows waitable timer](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createwaitabletimerexw) gave 32/32, p50 2.004 ms, p95 2.445 ms including waiting for the filter. This opt-in path costs materially more than native filters. No physical input was generated. See build/next/pairs.log and full.log.

# Tabbi 0.3.1 diagnostics

Synthetic CTL-472, Windows 10 x64, same machine and in-memory sink as below. With diagnostics off, the osu! worker took 52.42 ns/report versus 52.86 in 0.3.0 (median of three paired means, 128-report batches). With eight load threads these means were 59.22 and 74.67. Loaded p99.9 rose from 139.06 to 501.56 ns/report in this short run. Tail timings under contention vary, so these numbers do not establish an improvement in jitter. All coordinate checksums matched, with zero measured worker allocations.

A separate probe benchmark used 1,024 warm-up plus 3,072 timed reports per trial to fit the 4,096-entry queue without a GUI. In all ten trials with diagnostics active the final drain counted 4,096 pen reports, zero monitor misses, and 512 detailed samples with coordinates. Five-run median means were 190.79 ns/report with the analyzer and 181.02 with analyzer plus journal. Timed loops allocated nothing on the worker thread. These short trials exclude snapshot generation and do not measure USB latency, Windows input delivery or physical loss. See build/metrics/{pairs.log,cost.csv}.

# Tabbi 0.3.0 performance

Windows 10 x64, Ryzen 7 7435HS. Synthetic CTL-472 stream and in-memory output. The batch size was 128 reports with 8,192 timed batches per run. Each number below is the median of five runs in rotating order. All output checksums matched and the worker thread had zero measured allocations. Each logging run had a concurrent producer requesting one debug event per millisecond and a separate disk writer. The packet loop never logs.

| Instrumentation | Mean ns/report | p99 of batch averages, ns/report |
|---|---:|---:|
| Off | 57.06 | 85.94 |
| Journal only | 56.40 | 85.16 |
| Analyzer only | 166.78 | 237.50 |
| Analyzer and journal | 168.57 | 239.84 |

There is no clear journal slowdown in this sample. The analyzer adds clock reads, trace capture and decoding. It is opt-in. The small differences between rows with and without the journal are sensitive to scheduling. Run the input benchmark with TABBI_LOG_BENCH=1 to reproduce the four cases.

A separate three-round paired comparison against the archived 0.2.0 binary measured 55.14 → 54.72 ns for the osu! preset and 75.49 → 73.19 ns with eight additional CPU workers. Unloaded absolute mode measured 54.22 → 55.91 ns and loaded absolute 79.45 → 75.23 ns. These small shifts do not establish an overall speedup. Common trajectories and checksums matched. These tests exclude USB and OS delivery, real-time scheduling in a game and pen-to-screen latency.

# Tabbi 0.2.0 performance

Twelve paired runs per load level on the same Windows 10 Ryzen host as the 0.1.1 measurements below. Median per column, ns per report, 8,192 batches of 128, simulated CTL-472 motion with a checksum sink. Percentiles describe batch averages. Load uses eight CPU workers. Diagnostics are off in both versions. Background activity varied between sessions, so the baseline was measured again.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.1 absolute | 95.43 | 84.38 | 114.84 | 131.25 | 235.94 | 20.10 |
| 0.2.0 absolute | 64.61 | 55.47 | 84.38 | 95.31 | 125.78 | 15.39 |
| 0.1.1 osu | 92.37 | 83.59 | 111.72 | 124.22 | 164.06 | 13.73 |
| 0.2.0 osu | 64.83 | 56.25 | 84.38 | 94.53 | 137.50 | 13.38 |
| 0.1.1 chain | 128.18 | 116.41 | 155.47 | 174.22 | 267.19 | 20.87 |
| 0.2.0 chain | 103.41 | 90.62 | 128.12 | 140.62 | 217.19 | 18.11 |
| 0.1.1 plugin | 129.05 | 116.41 | 157.81 | 174.22 | 292.97 | 19.96 |
| 0.2.0 plugin | 100.10 | 89.06 | 128.12 | 142.97 | 233.59 | 18.24 |
| 0.1.1 absolute loaded | 129.89 | 128.12 | 144.53 | 358.59 | 1436.72 | 96.44 |
| 0.2.0 absolute loaded | 91.69 | 92.97 | 98.44 | 170.31 | 875.00 | 67.55 |
| 0.1.1 osu loaded | 126.77 | 126.56 | 141.41 | 308.59 | 1597.66 | 105.15 |
| 0.2.0 osu loaded | 92.69 | 92.97 | 100.78 | 178.12 | 927.34 | 72.00 |
| 0.1.1 chain loaded | 175.49 | 173.44 | 200.78 | 460.94 | 1784.38 | 125.45 |
| 0.2.0 chain loaded | 142.37 | 142.19 | 157.81 | 353.12 | 1422.66 | 144.95 |
| 0.1.1 plugin loaded | 176.33 | 174.22 | 203.12 | 489.06 | 1578.12 | 118.20 |
| 0.2.0 plugin loaded | 141.23 | 139.06 | 164.06 | 427.34 | 1375.78 | 128.16 |

In a separate 180-second continuous run the osu! worker processed 2,865,756,160 synthetic reports with matching checksums and zero measured allocations in the timed loop.

All common worker outputs and filter trajectories matched. No timed allocations or lost simulated motion outputs were detected. The 0.2.0 worker uses a single-writer atomic snapshot and avoids the CRT rounding path for absolute mouse output. Tests compare integer rounding against the previous formula at pixel edges and adjacent representable values. Synthetic results cannot determine USB packet loss or physical pen-to-screen latency. No GPU saturation or battery trial was run.

## Mapping only

The following rows exclude parsing, output and preview. As before, each built-in control is set to 35 for comparison. This means 35 ms for time smoothing and 0.35 mm for radial Anti-Chatter. These deliberately strong test settings differ from the preset with all filters off.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.1 absolute | 18.11 | 15.62 | 25.00 | 29.69 | 42.97 | 5.05 |
| 0.2.0 absolute | 17.62 | 14.84 | 24.22 | 28.12 | 46.09 | 4.76 |
| 0.1.1 smooth | 46.40 | 40.62 | 58.59 | 64.84 | 106.25 | 9.26 |
| 0.2.0 smooth | 46.63 | 41.41 | 59.38 | 67.97 | 89.84 | 12.56 |
| 0.2.0 smooth_ms | 68.50 | 62.50 | 80.47 | 92.97 | 135.94 | 9.47 |
| 0.1.1 deadzone | 49.61 | 42.19 | 60.94 | 69.53 | 122.66 | 11.36 |
| 0.2.0 deadzone | 47.37 | 42.19 | 60.16 | 67.19 | 90.62 | 8.29 |
| 0.2.0 chatter | 53.33 | 46.09 | 65.62 | 75.00 | 100.00 | 10.14 |
| 0.1.1 interpolate | 48.18 | 41.41 | 59.38 | 67.19 | 93.75 | 9.88 |
| 0.2.0 interpolate | 47.56 | 41.41 | 58.59 | 69.53 | 111.72 | 11.07 |
| 0.1.1 chain | 49.27 | 43.75 | 63.28 | 69.53 | 100.00 | 10.48 |
| 0.2.0 chain | 52.26 | 45.31 | 67.19 | 72.66 | 97.66 | 10.15 |
| 0.1.1 plugin | 49.52 | 43.75 | 64.06 | 71.09 | 110.16 | 11.14 |
| 0.2.0 plugin | 51.49 | 45.31 | 65.62 | 73.44 | 134.38 | 10.73 |

Changes to mapping alone were mixed. The timed filter evaluates exponential decay on active packets. Anti-Chatter uses squared distance inside the radius and computes a square root only outside. On the fixed 1 ms trajectory used below, 35 ms smoothing produced 257.724 px RMS deviation and 0.082 px/sample² RMS second difference. Anti-Chatter produced 17.816 px and 2.291 px/sample². Filters change movement and remain opt-in.

## WebView2 and native UI feasibility

On an isolated copy, scripts/measure-view.ps1 measured six WebView2 processes totaling 142.02 MiB of private bytes with the controller loaded. Closing the window left zero matching processes, with the Win32 host and daemon still active. The host itself measured 2.72 MiB before and 3.05 MiB after close. A separate smoke test recreated the controller and loaded the interface twice.

A native Win32 editor could reuse the current tray host and IPC, with common controls for fields and custom drawing for area and pressure plots. Replacing the WebView also requires revalidating text input, accessibility, DPI, localization and keyboard handling. Since the renderer already unloads during play, retain WebView2 until a functionally equivalent prototype demonstrates lower cost while editing.

## Earlier comparison

## Tabbi 0.1.1 performance on Windows x64

Windows 10 22H2 build 19045, Ryzen 7 7435HS, 16 logical processors, Rust stable 1.101.0 GNU, optimized build with thin LTO. The host had 17 HID paths and no tablet. Results exclude physical USB transport, actual SendInput and Ink injection, GPU load, application scheduling and rendering. Separate microbenchmarks cannot be added to estimate end-to-end latency.

## Input worker

`cargo bench --locked -p tabbi --bench input` runs the worker with in-memory CTL-472 reports and a checksum sink in place of Windows input. It measures parsing, mapping, construction of mouse INPUT, binding checks, statistics and preview publication. The 2,048-point synthetic path uses a 48 × 32 mm area on a 2560 × 1440 surface starting at x = −1280.

Each run warms up for 16,384 reports. Values are ns per report for 8,192 batches of 128, with nearest-rank percentiles and population standard deviation of **batch averages**. Each column gives the median of five runs alternating the old and new binaries. Load is eight additional normal-priority CPU loops in the benchmark process only.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.0 absolute | 117.37 | 116.41 | 120.31 | 128.91 | 175.00 | 5.09 |
| 0.1.1 absolute | 80.00 | 79.69 | 80.47 | 86.72 | 110.16 | 2.38 |
| 0.1.1 competitive | 80.69 | 79.69 | 82.03 | 91.41 | 150.78 | 5.21 |
| 0.1.0 absolute under load | 135.87 | 122.66 | 165.62 | 185.94 | 392.19 | 33.33 |
| 0.1.1 absolute under load | 97.21 | 85.16 | 125.78 | 131.25 | 330.47 | 22.10 |
| 0.1.1 competitive under load | 95.66 | 83.59 | 124.22 | 128.91 | 235.94 | 36.66 |
| 0.1.0 three filters | 128.73 | 127.34 | 131.25 | 135.94 | 167.19 | 4.54 |
| 0.1.1 three filters | 111.72 | 110.94 | 112.50 | 126.56 | 153.91 | 4.22 |
| 0.1.0 SDK Steady | 126.95 | 126.56 | 129.69 | 136.72 | 167.19 | 4.77 |
| 0.1.1 SDK Steady | 111.83 | 110.94 | 112.50 | 120.31 | 150.78 | 2.92 |

Each batch scenario produced 1,048,576 motion outputs for 1,048,576 valid reports with zero rejections and zero counted Rust allocator requests in the timed loop, including the baseline. This excludes setup, diagnostics capture, OS allocations and real transport loss. Coordinate and flag checksums matched across versions and both unfiltered modes. Competitive mode reduces ordinary preview publications by a factor of eight. It did not consistently outperform the new standard mode. Its standard deviation rose under load relative to the old version even as p99 and p99.9 fell.

Single-report samples include timestamp overhead. At the observed 100 ns resolution the tails are heavily quantized. These rows use 131,072 individual reports per run, without synthetic load.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.0 absolute | 145.02 | 100.00 | 200.00 | 200.00 | 200.00 | 58.81 |
| 0.1.1 absolute | 108.26 | 100.00 | 200.00 | 200.00 | 200.00 | 38.94 |

## Mapping and filter costs

The same benchmark runs mapping independently on already parsed reports at 35% filter strength. The chain runs smoothing, radial deadzone and linear interpolation in that order. Each row includes the common transform. Active filters and relative mode include a clock read for timeout handling. Absolute mode without filters needs no clock. Disabled filters are omitted at profile load.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.0 absolute | 36.95 | 36.72 | 37.50 | 41.41 | 53.12 | 1.76 |
| 0.1.1 absolute | 14.72 | 14.84 | 14.84 | 15.62 | 24.22 | 1.11 |
| 0.1.0 rotated | 36.86 | 36.72 | 37.50 | 40.62 | 50.00 | 1.42 |
| 0.1.1 rotated | 14.56 | 14.84 | 14.84 | 15.62 | 23.44 | 0.90 |
| 0.1.0 relative | 36.55 | 36.72 | 36.72 | 40.62 | 49.22 | 1.59 |
| 0.1.1 relative | 35.34 | 35.16 | 35.94 | 39.84 | 50.78 | 1.34 |
| 0.1.0 smooth | 39.27 | 39.06 | 39.84 | 43.75 | 57.03 | 2.40 |
| 0.1.1 smooth | 39.03 | 39.06 | 39.84 | 42.97 | 53.12 | 0.92 |
| 0.1.0 interpolate | 38.65 | 38.28 | 39.06 | 45.31 | 56.25 | 1.80 |
| 0.1.1 interpolate | 39.75 | 39.84 | 39.84 | 44.53 | 59.38 | 1.47 |
| 0.1.0 deadzone | 39.07 | 39.06 | 39.84 | 42.97 | 55.47 | 2.30 |
| 0.1.1 deadzone | 40.18 | 39.84 | 40.62 | 43.75 | 55.47 | 1.61 |
| 0.1.0 chain | 47.78 | 47.66 | 48.44 | 51.56 | 67.97 | 2.25 |
| 0.1.1 chain | 41.90 | 41.41 | 42.97 | 51.56 | 87.50 | 3.79 |
| 0.1.0 plugin | 48.38 | 47.66 | 48.44 | 52.34 | 63.28 | 1.96 |
| 0.1.1 plugin | 41.89 | 41.41 | 42.19 | 46.88 | 59.38 | 1.90 |

Single-stage interpolation and deadzone cost about 1 ns more here. The full chain and SDK mean costs decreased, with higher p99.9 for mapping the chain alone. Normalized strengths and squared deadzone radii are computed once. No prediction, extra smoothing, SIMD dispatch, global timer changes or realtime scheduling was added.

### Motion comparison

At a fixed 1 ms interval, the first cycle settles the filters and the next cycle is measured. Deviation is RMS distance from the unfiltered position in pixels. The second difference is RMS of the discrete acceleration vector in pixels per sample squared. Lower values indicate less rapid change on this path. This is a trajectory comparison, independent of CPU timing jitter. Results matched the previous implementation to six decimal places.

| Path | Deviation | Second difference |
|---|---:|---:|
| absolute | 0.000000 | 2.901095 |
| smooth | 4.110671 | 1.567223 |
| interpolate | 1.680240 | 2.164010 |
| deadzone | 9.195091 | 17.945372 |
| chain | 13.129281 | 12.960092 |
| plugin | 0.778846 | 2.530313 |

The deadzone increases discrete acceleration on this small-area trace because it holds a point until a threshold is crossed. The preset ships with all filters off. Tests cover 15,201 direct vs competitive samples, 0.1 mm edges at cardinal rotations, negative monitor origins, pixel rounding and filter history after timeouts, lifts and rejected packets.

## Windows I/O

One local byte pipe supplied prefilled 10-byte reads through the production overlapped transfer function, 4,096 batches of 128. No HID or USB timing is included. Each row is a single release run.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.0 ready read | 933.00 | 920.31 | 978.91 | 1143.75 | 1632.03 | 48.63 |
| 0.1.1 ready read | 724.14 | 715.62 | 767.97 | 850.78 | 1021.88 | 28.56 |

A separate ResetEvent call cost about 214 ns. Only one operation owns the manual-reset [OVERLAPPED event](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-overlapped). Pending reads and writes reset it, allowing removal of an extra call per operation. The cancellation test, including a deliberate 10 ms sleep, took 106.77 ms before and 10.57 ms after replacing timeout polling with a dedicated stop event. Synchronous vendor feature calls still depend on the device driver.

The existing `pipeline` benchmark accepted all 524,288 synthetic reports. Parser plus default mapping fell from 54.98 to 35.67 ns on average, p95 from 55.47 to 35.94 ns and p99 from 64.84 to 36.72 ns.

## Daemon and status traffic

A portable daemon with default settings, output off, no GUI and no tablet served 20,000 successful consecutive status requests from the same Rust client. This stresses the pipe above normal UI frequency. The old daemon returned three profiles every time. The new one returned four on first load, then reused the configuration revision. The test measured daemon processor time only. Small memory differences are noisy.

| Version | Full / repeated bytes | Wall ms | CPU ms | Working set MiB | Private MiB |
|---|---:|---:|---:|---:|---:|
| 0.1.0 | 1720 / 1720 | 3273 | 1125 | 7.05 | 1.93 |
| 0.1.1 | 2287 / 277 | 2343 | 750 | 6.91 | 1.82 |

Mean time through first CLI status over 12 launches was 58.70 and 53.58 ms respectively. After ten idle seconds the working sets were 6.95 and 6.91 MiB and private bytes were 1.84 and 1.81 MiB. Neither process advanced the CPU counter at the observed resolution. This does not establish zero CPU use. No energy measurement was made.

## Original OpenTabletDriver

Matched C# v0.6.8.1 and Rust parser inputs, warmup and checksum checks follow the [protocol benchmark](PROTOCOLS.md). Only parsing was compared with C#. The Rust decoder code is unchanged between the two Tabbi releases. Values are ns per report, based on 4,096 batches of 128.

| Case | Mean | p50 | p95 | p99 | p99.9 | SD |
|---|---:|---:|---:|---:|---:|---:|
| OTD IntuosReportParser | 33.43 | 31.25 | 35.94 | 45.31 | 1072.66 | 45.32 |
| Tabbi IntuosReportParser | 18.74 | 18.75 | 18.75 | 19.53 | 22.66 | 0.37 |
| OTD XP_PenReportParser | 31.04 | 28.91 | 33.59 | 38.28 | 1051.56 | 38.26 |
| Tabbi XP_PenReportParser | 14.21 | 14.06 | 14.84 | 14.84 | 18.75 | 0.45 |
| OTD GianoReportParser | 31.05 | 28.91 | 32.81 | 38.28 | 1075.00 | 43.61 |
| Tabbi GianoReportParser | 14.20 | 14.06 | 14.84 | 14.84 | 18.75 | 1.57 |
| OTD IntuosV2ReportParser | 40.18 | 37.50 | 42.19 | 47.66 | 1210.94 | 57.36 |
| Tabbi IntuosV2ReportParser | 17.99 | 17.97 | 18.75 | 18.75 | 21.88 | 0.44 |

## Reproduction

Dot-source dev.ps1 in PowerShell on Windows x64. Keep the two optimized input benchmark executables in separate paths. Pass them to `./scripts/compare.ps1 -Baseline <old.exe> -Candidate <new.exe> -Rounds 5 -Load 8`. The script saves per-run CSV, motion results and a median table under build. It checks outputs, hot-loop allocations and trajectory checksums. The 0.1.0 executable used an adapted harness with the original worker and explicit live timestamp.

- `cargo bench --locked -p tabbi --bench pipeline`
- `cargo bench --locked -p tabbi-protocols --bench parsers -- --otd`
- `cargo test --release --locked -p tabbi --lib hid::tests -- --include-ignored --nocapture --test-threads=1`
- Build the daemon and `cargo build --release --locked -p tabbi --example poll`, then run `./scripts/measure.ps1 -Binary <tabbi-cli.exe> -Iterations 12 -Seconds 10 -Polls 20000`.

For hardware qualification, alternate the drivers on the same tablet, USB port, display and application. Measure read completion to output, physical motion to display, packet loss, sustained CPU and GPU load, mixed DPI and reconnect separately on Windows 10 and 11. See [test matrix](../COMPATIBILITY.md).

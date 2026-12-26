# Report decoding on Windows x64

The crate ports [OpenTabletDriver v0.6.8.1 report decoders](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6/OpenTabletDriver.Configurations/Parsers) and [generic tablet layouts](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6/OpenTabletDriver.Plugin/Tablet) by the OpenTabletDriver contributors under LGPL-3.0-or-later. All runtime code in this crate is safe Rust, with no external dependencies. C# is used only in the opt-in test and benchmark harness.

## Coverage

All 54 parser class names referenced by the 361 JSON files resolve in the registry. One configuration can reference several interfaces. An identifier count includes digitizer and auxiliary entries, even if they share the same USB IDs.

| Family | Classes in database | Identifier entries |
|---|---:|---:|
| Wacom | 22 | 204 |
| XP-Pen | 6 | 131 |
| UC-Logic | 4 | 115 |
| Huion | 4 | 59 |
| Veikk | 4 | 20 |
| Generic tablet, auxiliary and skip-byte | 3 | 19 |
| Acepen, Bosto, FlooGoo, Genius, Lifetec, RobotPen, Silvercrest, ViewSonic, XENX and Xencelabs | 11 | 25 |
| Total | 54 | 573 |

The registry also accepts TiltTabletReportParser, TenMoonReportParser and WacomDriverIntuosV3ReportParser from the reference source. These three have no entries in this database.

Create one `Parser` per open HID collection using the full `ReportParser` field or the exact short class name. Pass the original bytes with the report ID. Check the actual read length against the selected HID capabilities before parsing. Several XP-Pen devices use the same class and different lengths. Recreate the parser on reconnect. Class names never trigger runtime code loading.

* `Parser::parse` yields pen coordinates, pressure, side buttons, integer tilt, eraser, auxiliary keys, first wheel movement or pen exit. Bit zero denotes the first button. A missing auxiliary field leaves its previous state in place. Ignore absent reports, including unhandled status codes.
* `extended::ExtendedParser` adds a borrowed snapshot of up to 16 contacts, tablet mouse, proximity, tool ID, serial, rotation, ring state and a second wheel when present. Its `primary` field is the regular report. Consumers can use this parser instead of `Parser` without decoding a packet twice. These extra channels are tested at decoder level only. They are outside the base Windows output path.
* Relative wheel-only packets reuse the current key mask. Absolute Wacom and Huion rings use the shortest signed delta with 72 and 12 positions respectively. The first contact produces zero steps. The first ring switch follows the auxiliary keys in the bitmask. Fma tilt is rounded to integral degrees. Other angles retain the device conventions from OTD.
* Intentional safety choices include rejecting truncated records, invalid Acepen switch masks and invalid Genius button indices. A legacy rotation frame requires a preceding pen frame. An explicit lift clears stale tool state. Some short descriptors, including 5-byte Bamboo and Cintiq entries, cannot carry the referenced layout. These require physical verification. Input with enough fields but the wrong matched HID length must be dropped by the reader.

## Reproduction

From the repository root, use a Windows x64 Rust toolchain. The ordinary tests run without a reference checkout. The opt-in comparisons require Git, PowerShell 7 with C# 12 support and an unmodified trusted checkout of the exact reference revision. Set `TABBI_OTD_REF` to an existing checkout or, if absent, clone once under `.tools/otd`.

```powershell
cargo test -p tabbi-protocols --lib
git clone --branch v0.6.8.1 --depth 1 https://github.com/OpenTabletDriver/OpenTabletDriver.git .tools/otd
cargo test -p tabbi-protocols --test differential -- --ignored --nocapture
cargo bench -p tabbi-protocols --bench parsers -- --otd
```

The 15 unit tests include exhaustive 16-bit pressure round trips and a deterministic fuzz smoke test. Both parser APIs receive pseudo-random buffers of lengths 0 to 1101 and every two-byte header for each registered class. The differential test compiles the original report classes in memory, checks their source revision, feeds valid synthetic packets and compares 456 primary results and 226 individual extended fields. All 682 comparisons passed on the test host. The fixture set cannot establish physical support for a model. No real input is generated.

## Parser microbenchmark

One local run on Windows 10 build 19045, AMD Ryzen 7 7435HS, Rust 1.101.0 x86_64-pc-windows-gnu, PowerShell 7.7 and .NET 11. The original C# code is optimized with tiering disabled for the benchmark process. Both implementations warm up for 65,536 reports, then parse synthetic pen packets with changing X coordinates. X and pressure checksums must match. Statistics use nearest-rank percentiles and population standard deviation as jitter. All times are nanoseconds per report.

| Layout | Implementation | Mean | p95 | p99 | Std. dev. |
|---|---|---:|---:|---:|---:|
| Intuos | OTD | 76.28 | 100 | 400 | 5,263.78 |
| Intuos | Tabbi | 48.41 | 100 | 100 | 56.31 |
| XP-Pen | OTD | 199.82 | 100 | 400 | 29,974.26 |
| XP-Pen | Tabbi | 43.91 | 100 | 100 | 51.47 |
| Giano | OTD | 59.21 | 100 | 400 | 1,205.23 |
| Giano | Tabbi | 42.59 | 100 | 100 | 50.42 |
| Intuos V2 | OTD | 64.29 | 100 | 500 | 1,687.96 |
| Intuos V2 | Tabbi | 46.47 | 100 | 100 | 51.11 |

Individual timings include the clock overhead, one byte update and checksum consumption. The observed 100 ns timer granularity and scheduling outliers dominate these 65,536 measurements. The table below uses 4,096 timed batches of 128 reports to amortize the clock cost. Its percentiles describe **batch averages**.

| Layout | Implementation | Mean | p95 | p99 | Std. dev. |
|---|---|---:|---:|---:|---:|
| Intuos | OTD | 37.90 | 50.78 | 57.81 | 86.75 |
| Intuos | Tabbi | 19.16 | 19.53 | 22.66 | 0.93 |
| XP-Pen | OTD | 35.80 | 43.75 | 54.69 | 82.23 |
| XP-Pen | Tabbi | 14.42 | 14.84 | 14.84 | 0.46 |
| Giano | OTD | 35.19 | 39.84 | 50.78 | 94.02 |
| Giano | Tabbi | 14.56 | 18.75 | 21.88 | 2.27 |
| Intuos V2 | OTD | 36.07 | 39.84 | 50.78 | 89.54 |
| Intuos V2 | Tabbi | 17.45 | 19.53 | 21.88 | 1.15 |

The two harnesses run sequentially with different runtime and object representations. OTD also decodes fields omitted by the basic Rust path. Repeat on an idle target PC before drawing conclusions. USB delivery, driver scheduling, GUI, mapping, filters, Ink output, system CPU and memory use, startup and hardware packet loss require separate measurements.

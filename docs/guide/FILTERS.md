# Choosing a filter

[Guide](../GUIDE.md) · [Built-in filters](#native) · [Adapters](#adapters) · [SDK programs](#sdk) · [Original DLLs](PLUGINS.md) · [Русский](FILTERS.ru.md)

If the cursor moves while the pen is still, start with the [jitter check](HOWTO.md#jitter). If lines already look clean and you can stop where you want, leave the list empty. Averaging can delay movement. A threshold can hide an intentional short stroke.

## Compare two settings

1. Duplicate the profile. Choose Advanced controls in Settings. In Filters, turn on Bypass all filters and apply.
2. Draw a slow diagonal, trace a few tiny circles and stop sharply at a mark. Pick the one problem that bothers you most. Compare the original and processed paths in the [input analyzer](../GUIDE.md#diagnose).
3. Turn bypass off. Add one stage, click Apply and repeat the test on the same area. Change one value at a time. If the mark gets harder to hit, lower the value or turn the stage off.
4. Use `+ A/B` to keep a copy of each setup. A snapshot holds the built-in chain and bypass switch for that profile in this window. It leaves out original DLLs. Save edits before recalling a snapshot. Recall can apply the change immediately.

Bypass also skips filters in the OTD pipeline. DLL tools, bindings and output modes may still run. Disable those entries in the profile to rule them out. Switching Competitive Mode leaves the chain and values intact.

Filter CPU time shows how long the calculation took. A fast calculation can still make a line trail behind your pen if it gives old points a lot of weight.

<a id="native"></a>
## Built-in filters

Adding a built-in filter turns it on. Each profile holds up to 12 stages including adapters and SDK programs. They run from top to bottom. Each stage receives the previous result. Use the arrows to try a threshold before smoothing. In the reverse order, smoothing may shrink a movement enough for the threshold to swallow it.

Type a number or move the slider. Expand the details to see the formula or the SDK steps. Reset beside a field restores one value. Resetting a stage restores its defaults and selects both pen states. The switch preserves settings. The bin removes the stage. Click Apply after editing.

Filters start in Both. Choose Hover if only the pointer above the surface shakes. Choose Contact to steady a drawn line while keeping hover direct. The boundary depends on raw pressure and the [tip threshold](../GUIDE.md#pen). A stage limited to one state starts fresh when you enter it. History also resets after a pause.

### Smoothing

Starts at 25%, range 0 to 100%. Each report keeps some of the previous position. At 25% the old point contributes 24.5%. At 100% it contributes 98%. Zero passes the new point through. Increasing the value steadies a rough line but makes the pointer take longer to catch up. The effect varies with report rate. Draw a zigzag and decrease the value if the corners round off.

### Time smoothing

Starts at 3 ms, range 0 to 1100 ms. This stage uses the elapsed time between reports. If you move suddenly and stop, the pointer covers about 63% of the distance in the chosen time. That number describes the filter response. Other factors affect when you see the line on screen.

Increase the time if a slow stroke looks wavy. Reduce it if the cursor keeps moving after you stop. Zero passes motion through. Move between two marks several times and compare the stops.

### Dead zone

Starts at 0.05 mm, range 0 to 1 mm. While the pen stays closer than this radius to the last output point, the cursor holds still. At the boundary it jumps the whole distance. A larger radius steadies a resting pen but can make a short line start abruptly. Reduce it if a one-pixel adjustment is difficult. Try the beginning of a fine stroke. Zero removes the threshold.

### Anti-Chatter

Also starts at 0.05 mm, range 0 to 1 mm. The cursor holds still inside the circle and on its edge. Beyond the edge it moves only the remaining distance. For a 0.12 mm movement with a 0.05 mm radius, the output moves 0.07 mm.

A larger radius hides more shake but may leave you just short of the target. A smaller one makes tiny corrections easier. Zero passes the whole movement. Approach a mark from opposite directions. If the difference matters, reduce the radius or turn the stage off.

### Interpolation

Starts at 25%, range 0 to 100%. This blends each point with the previous output. The previous point contributes half the selected percentage, up to 50%. The filter doesn't insert extra reports. Increase the value to soften uneven steps or lower it to zero for direct motion. Draw small circles quickly. Reduce the value if the circles shrink.

<details>
<summary>What the assistant changes</summary>

Lowest latency enables bypass. Balanced suggests 2 ms of time smoothing and Smoother motion suggests 4 ms. Reduce jitter uses a recent stationary measurement to pick an Anti-Chatter radius between 0.01 and 0.10 mm. Without a suitable reading it suggests 0.03 mm. Manual tuning leaves the choice to you.

Try this alone turns off earlier built-in stages and adds the selected one. Check the list before applying. Keep an A/B snapshot or a duplicate profile to get back.

</details>

<a id="adapters"></a>
## Built-in OTD adapters

With Advanced controls on, open the adapter catalog in Filters. These run Tabbi's own implementations. To run the author's code, install the [original DLL](PLUGINS.md). A new adapter starts off. You can have one stage of each kind. Check units before copying values.

**HawkuFilters.** Smoothing starts at 2 ms, range 0 to 1000 ms. As with time smoothing, raising the value steadies the line and slows stops. Zero removes smoothing. A migrated HawkuV1 stage may show about 2.01 ms and allows up to 1100 ms. Try a sharp turn at your usual speed.

**Devocub Anti-Chatter.** This holds the pen more firmly near its previous position. Compare slow hatching with a fast sweep. If fine movements disappear, try lowering G or raising X first.

| Setting | Effect |
| --- | --- |
| L, 2 ms, 0 to 1000 | Time to cover 90% of a step before the adaptive adjustment. Higher values smooth the response, lower ones speed it up. At zero the adjustment can still apply. |
| G, 1, 0 to 10000 | Gain. Increasing it holds back small steps more strongly. Zero removes the variable part. |
| X, 0 mm, 0 to 100 | Added distance. Raising it gives small movements more freedom. Lowering it holds them back. |
| Y, 1, −100 to 100 | Baseline. Raising it slows even fast moves. Lowering it makes the response sharper. |
| n, 3, 0 to 50 | Exponent. When distance plus X is below 1 mm, raising n increases resistance. Above 1 mm it does the reverse. Lowering n evens out the difference. |

G, Y and n have no units. For distance `d` in mm from the last output the divisor is `Y + G / (d + X)ⁿ`. Turn the stage off to compare with unfiltered motion.

**Kuuube.** RAW starts at 2 screen pixels and SMOOTH at 6 digitizer lines. Both accept 0 to 100. Raising the value steadies a resting pen but may hide the last fine adjustment. Lowering it brings back small moves along with the noise. Test a small target after changing displays or area. Turn the stage off for comparison even if the value is zero. Both variants are incompatible with Relative mode.

<a id="sdk"></a>
## JSON filters

In Advanced controls, import the [example](../../examples/steady.json) in the Plugins section of Filters. An SDK v1 program holds 1 to 8 steps in up to 16 KiB. Turn the new stage on manually. Strength starts at 100% for the full result. At 0% the input passes through. Importing a higher version with the same ID preserves strength and the switch.

- `damp` (0 to 0.98) removes a fraction of movement. Higher values take longer to reach a mark.
- `snap` (0 to 2 mm) drops small movements on each axis. A high threshold can turn a diagonal into stairs.
- `limit` (0.01 to 100 mm per report) caps step length. A low cap slows long sweeps.
- `power` (0.25 to 4) shapes pressure. At 1 it stays linear. Above 1 the middle gets lighter, below 1 it gets heavier. Compare light and heavy strokes.

[SDK format](../SDK.md) · [If a filter has no effect](TROUBLESHOOTING.md#plugins) · [Back to the guide](../GUIDE.md)

# Setting up Tabbi for everyday tasks

[User guide](../GUIDE.md) · [Troubleshooting](TROUBLESHOOTING.md) · [Русский](HOWTO.ru.md)

[First run](#first) · [osu!](#osu) · [Copy an area](#transfer) · [Drawing](#draw) · [Pressure](#pressure) · [Jitter](#jitter) · [Two displays](#monitors) · [App profiles](#switch) · [Move from OTD](#otd) · [Recovery](#recover) · [Report a problem](#report)

<a id="first"></a>
## Move the pointer for the first time

1. Download [Setup or Portable](../../README.md#choose-a-download). Install for your account or extract the entire Portable archive to a writable folder.
2. Quit other tablet apps from the tray. Connect the tablet and open Tabbi. In the wizard, check the model, select Desktop and choose one screen. Finish with input off.
3. Move the pen and look for readings in Pen & buttons. In Overview, turn on Enable pen input and click Apply.
4. Hover at all four corners of the tablet. You should reach the corresponding corners of the selected display.

To stop, turn input off and apply. Before returning to your previous driver, choose Exit from Tabbi's tray menu.

<a id="osu"></a>
## Pick an area for osu!

1. Duplicate the gaming profile. Choose Absolute in Overview. In Mapping select the gaming display and crop the tablet to the screen ratio.
2. Keep the center in a comfortable place. If the tablet is large enough, try widths of 100 and 70 mm with matching heights. On a 16∶9 display those heights are 56.25 and 39.375 mm. Use the `+` buttons beside A and B to keep both versions.
3. Apply each version. On the desktop, move from edge to edge several times and try stopping on a small icon.

At 70 mm your hand travels 30 mm less. A 1 mm error moves the pointer about 1.43 times as far. If you keep overshooting, try a width in between. Recall A before closing the window or select the original profile. Save your choice in the area library.

<a id="transfer"></a>
## Copy a familiar area from another driver

1. Note the full active size, area edges, angle and display. Check the units and whether X and Y refer to a center or a corner. Duplicate your Tabbi profile.
2. For digitizer units, multiply the area width in units by the tablet's full width in mm and divide by the full X range. Repeat with height and Y. For example, 7000 out of 15000 units across a 150 mm tablet gives 70 mm.
3. Select the same display. Enter width, height and **center**. If X runs from 10 to 80 mm, width is 70 and center X is 45. Set the angle. Turn off cropping if you've already copied the final rectangle.
4. Apply and compare the center and edges. With the same display and tablet sizes you should cover the screen with the familiar hand movement.

If only one axis feels wrong, check units and [aspect ratio](../GUIDE.md#map). Select the original profile to undo.

<a id="draw"></a>
## Set up a drawing app

1. Duplicate Draw, choose Windows Ink and select the display with your canvas. Crop to the screen ratio.
2. Select Windows Ink in your app if it offers a choice. Pick a brush whose size responds to pressure. Start with a straight pressure curve and no filters.
3. Apply, enable input and open a blank document. Draw a stroke from light to firm, then draw a circle.

The stroke should gradually widen and the circle should stay round. For a constant width, [check pressure](TROUBLESHOOTING.md#pressure). To go back, restore your previous profile and the app's original input setting.

<a id="pressure"></a>
## Make a light touch less sensitive

1. In Pen & buttons, note the threshold and three curve values. Watch when the pen starts reporting pressure.
2. For unwanted clicks, raise the threshold slightly. If the stroke starts at the right moment but looks too thick, keep the threshold and lower the output at 25% input, for example from 25 to 15%.
3. Apply and repeat with the same brush. Light strokes should get thinner while a firm press still reaches full width.

If the start of the stroke disappears, restore the threshold. Reset restores a straight line. Re-enter your notes to restore a custom curve.

<a id="jitter"></a>
## Reduce cursor shake

1. Duplicate the profile. Enable filter bypass and apply. Quit other tablet apps and put the tablet on a steady surface.
2. Start a measurement in Diagnostics. Compare a stationary hover, contact and a slow line. If you only see noise while hovering, select Hover for the filter.
3. Turn off bypass and add just Anti-Chatter. Try a small radius such as 0.03 mm. Apply and compare a stationary point and a short stroke.

Look for a steadier pointer that can still draw the short stroke. If the pointer stops short of your target, reduce the radius or turn the stage off. [Compare with Dead zone](FILTERS.md#native).

<a id="monitors"></a>
## Use two displays

1. Check the display arrangement in Windows. In a copy of the profile, open Mapping and choose your drawing display under Screen.
2. Leave the screen size on automatic. At 150% scaling there's no need to multiply the width again. Apply and check the corners.
3. Duplicate that profile and select All. Apply and move across the tablet.

The first setup confines the pointer to one screen. The second crosses the boundary. The combined rectangle includes gaps between displays. Switch back to the first copy for one screen.

<a id="switch"></a>
## Switch between a game and an editor

1. Turn on Advanced controls. Make two profile copies with distinct names such as Game and Canvas. Give Game an absolute mapping and your gaming area. Give Canvas Windows Ink and your drawing display.
2. In Application enter `osu!.exe` for Game. For Canvas, copy the editor's executable name from the Details tab in Task Manager. Include `.exe` and leave out the directory. Check for duplicate rules higher in the list.
3. Select Desktop with no app binding. Turn on Switch profiles automatically and apply. Switch between windows. Returning to Tabbi changes the foreground app again.

You should get different areas in the game and editor, then Desktop when neither has focus. To undo, turn off automatic switching and select a profile manually.

<a id="otd"></a>
## Move from OpenTabletDriver

1. Copy OTD's `settings.json`, quit OTD and export your Tabbi settings. If you've configured DLLs, also [back up the data folder](../GUIDE.md#profiles) after exiting Tabbi. JSON exports omit DLL entries.
2. In Profiles, choose Import and open the copy. Read the skipped settings. For a preview without writing, run `tabbi-cli.exe validate settings.json` from the folder containing the copy, using the full path to the executable if needed.
3. Confirm only when ready to replace the entire set of profiles. Tabbi pauses input and disables global shortcuts. Check the display, center, rotation, threshold and buttons. [Install the plugins you need](PLUGINS.md#import) separately.
4. Enable input and apply. Check the edges and button actions on a blank document.

Close the preview to cancel. After confirmation, import your own export or [restore a backup](#recover).

<details>
<summary>Which settings carry over?</summary>

Tabbi reads tablet names, standard output modes, area sizes, tablet rotation, X/Y sensitivity, relative reset time, tip threshold and some keyboard and mouse bindings. An OTD center becomes a stored top-left corner. The editor still shows the center. A custom mode can fall back to Absolute and an unknown binding can be empty.

Check pressure and tilt switches, wheel and eraser actions, tools and complex shortcuts by hand. Native [adapters](FILTERS.md#adapters) cover selected parameters from Hawku, Devocub and Kuuube. Compare behavior before relying on them. [Field notes in Russian](../../MIGRATION.md).

</details>

<a id="recover"></a>
## Get your settings back

1. Discard pending edits in the edit bar. If you've been working on a copy, select the original profile.
2. If you saved over the original, exit Tabbi and copy the data folder before saving again. Reopen Tabbi and check Saved revisions in Profiles. Alternatively, open Settings → Recovery and choose Restore backup if the previous version is the one you need.
3. If an extension causes the problem, Safe mode saves settings with DLL entries removed. Restore an appropriate backup or import your own JSON afterward.

Recovery leaves input off. Check the profile before enabling it. If you restored the wrong set, exit Tabbi and return to the folder copy under the same Windows account.

<a id="report"></a>
## Report a problem

1. Note the Tabbi version, package, Windows version, exact model and connection. Describe what you expected and how to reproduce the problem.
2. Repeat in a blank document with a profile copy. Say whether it happens with filters and DLLs off. If relevant, start a short measurement in Diagnostics, stop it and export.
3. Review the file. Remove personal data, names, paths and unnecessary pen traces. Use [Issues](https://github.com/xsytys/Tabbi/issues) for ordinary bugs and the [private channel](../../SECURITY.md) for security reports.

Aim for instructions someone else can follow. Attachments are optional. Stop measuring, return to your original profile and remove the test copy when you're done.

[What goes into the files](../../PRIVACY.md) · [Back to the guide](../GUIDE.md)

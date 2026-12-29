# Original OpenTabletDriver plugins

[Guide](../GUIDE.md) · [Install](#install) · [Import](#import) · [Configure](#edit) · [Remove](#remove) · [Русский](../PLUGINS.md)

Open **Filters → OTD · .NET 10 → Plugins**. Tabbi runs original DLLs in a separate process with Plugin API 0.6.8.1. If all you need is a small jitter threshold, try the [built-in filters](FILTERS.md) first. They work without that process. Enabling an adapter and its namesake DLL can filter the same motion twice.

> [!WARNING]
> Trusting a DLL lets third-party code run with your permissions, even during inspection. A separate process still has access to files, the network and devices. Check the source, author and package contents before granting access. Leave the package untrusted if you're unsure.

<a id="install"></a>
## Install from the catalog

1. Select the profile. For a first test, duplicate it, pause input and click Apply.
2. Open Plugins. Tabbi ships with a catalog snapshot. Sync it for recent entries. New installations check automatically by default. Existing installations keep their preference.
3. Search by name, author or version. Check that the supported range includes 0.6.8.1. A ⊘ marks an incompatible entry. When moving a setup, try the same compatible plugin version first.
4. Click Install. Tabbi downloads the archive and compares its SHA-256 with the catalog entry. A match confirms that you got the expected file. Installing leaves its features inactive.
5. If you trust the package, approve the DLL and click Inspect. One package can expose several classes. Add the one you need, such as a filter, to the selected profile.

<a id="import"></a>
## Use a local file or OTD settings

Expand Import · DLL / ZIP / OTD. Enter a full file or folder path and click Import. Folder imports take top-level DLLs. Use the original ZIP for packages with nested libraries. To reuse an existing OTD installation, choose Find OTD plugins and import the folder you want.

To copy properties, enter the path to a copy of `settings.json` and choose OTD settings. Then open the class. If its full name matches `Path`, a preset selector appears. Pick the profile for the right tablet and check the fields. This imports class settings. If you're also [moving areas and profiles](HOWTO.md#otd), do that first.

<a id="edit"></a>
## Edit properties and order

Check units, ranges and choices in the class editor. Expand JSON to inspect more complex values. For bindings, 0 means the tip and 1 to 32 refer to pen buttons. Your pen may only report a few of those numbers.

Click Done. New entries start enabled. A profile holds up to eight DLL entries. Adding the same class again replaces its entry. Check the switch, click Apply and enable input. Compare a stroke on a blank canvas with the entry off and on.

Arrows change order within a stage. Internal and PreTransform run before coordinate mapping. PostTransform follows it. Moving a row can't change the stage its author chose. Turn off global filter bypass when testing a filter. Read the author's instructions before trying a new output mode.

<a id="remove"></a>
## Disable, update or remove

| Goal | Steps |
| --- | --- |
| Test without the plugin | Uncheck the class in the profile and apply. Values stay in place. |
| Update | The new version installs alongside the old one. Review and approve the new package separately. Add the same class to the intended profile and compare its properties. Keep the old version until you've tested the new one. |
| Revoke trust | Pause input, disable entries and apply. Choose Revoke for the package. Exit from the tray to stop remaining Tabbi processes. |
| Uninstall | With input paused, remove references to that version from every profile, including disabled entries. Apply, then delete the package in the catalog. Older backups can still contain settings. |

## Competitive Mode

This mode refreshes the preview less often and keeps your filters and values. A fresh gaming profile starts with an empty chain. Smoothing may add delay.

Catalog inclusion and Tabbi tests don't imply osu! approval. ScriptRunner can run scripts, Cycle Keybind alternates keys and DualActionBinds can assign multiple actions. Review your bindings and the [osu! rules](https://osu.ppy.sh/wiki/en/Rules) before playing.

## What testing covers

The [compatibility matrix](../../PLUGIN_COMPATIBILITY.md) distinguishes installation, loading and behavior. A DLL can open and show properties yet expect a different data stream. When a group sends coordinates back to Rust, it can return at most one result per input report. This path can't reproduce an independent asynchronous event rate. A custom output mode uses the original OTD event pipeline.

The input path focuses on pen data, tip and side buttons. Full compatibility with an external daemon, touch, auxiliary HID streams and separate programs shipped in packages remains unverified. A load failure or late reply stops the worker.

[Troubleshoot plugins](TROUBLESHOOTING.md#plugins) · [Back to filters](FILTERS.md)

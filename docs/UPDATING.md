# Updating Tabbi

[Settings](GUIDE.md#preferences) · [If a check fails](guide/TROUBLESHOOTING.md#updates) · [Русский](UPDATES.md)

> [!NOTE]
> On [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1), Stable can return 404 until the first stable release. For previews choose Settings → Updates → Beta, click Apply, then Check. The beta.2 changes described here are still in source.

Open **Settings → Updates**. With automatic checks enabled, a release build checks at startup and daily. Starting with beta.2 these requests wait until setup is saved. Only successful checks for the same repository, channel and installed version are reused for up to 24 hours. Manual checks bypass this cache and respect server rate limits. The default is **Stable**. Select **Beta** to see previews, save and use **Check**. There are no Nightly builds. The project publishes three numeric fields with an optional `-beta.N` suffix. The updater compares numeric fields, orders beta numbers numerically and ranks a final release above its betas. Other tag formats are rejected.

**Update** on the notice starts a download. **Later** hides the notice for this session. **Skip this version** suppresses that channel’s notice for that version. A manual check still lists it. Turn off notifications to keep checking quietly. Release history shows up to eight recent checks with distinct versions.

For a full upgrade choose **Tabbi**. Save edits and pause output before confirming installation. The regular and Net10 editions have separate signed manifests. Setup and the standard Portable edition use the same application files. The updater leaves the Portable marker, shortcuts, profiles and startup choice in place. It runs with your account’s permissions.

Only install a component separately if Tabbi offers it for your version. The Rust driver and plugin host use separate packages and restart Tabbi. The HID pack covers eligible definitions without initialization commands. Other definitions ship with the application. Updating plugin metadata leaves DLL installation and trust to you.

In beta.2 language and filter packs refresh in the current window. Reopen the OTD plugin manager to see a new plugin catalog. Restart Tabbi to load a new tablet database.

## Moving from the local 1.0.0 preview

Keep a separate copy of the old application and its settings before upgrading. In the published 1.0.1-beta.1 build, manual rollback to 1.0.0 may leave the beta installed. The old interface predates the startup acknowledgement. This only affects a return to the local preview. If you need that preview, exit the beta from the tray and use your trusted backup.

## When something goes wrong

- If the connection drops, run Check again when online. GitHub may ask clients to wait. A missing channel file can mean the channel has no releases yet. Verify the repository and channel. Beta.1 may show HTTP 404.
- A damaged download, wrong architecture, mismatched runtime, missing signature or older version stops installation. Verify the selected channel and disk space. Never disable Windows security checks or replace the trusted certificate to work around an error.
- Keep the installation directory writable and allow room for the package, rollback files and unpacked copy. After interruption reopen Tabbi under the same Windows account. Do not remove `.tabbi-update` while a transaction is pending.
- A failed startup triggers restoration of the previous binaries and protected settings. The error is recorded in `update-error.json` in the data directory. Manual rollback changes application files and preserves your current profiles. If Windows cannot launch either executable, back up your data and recover the same edition from a trusted distribution.

## Trust boundary

Tabbi fetches the CMS envelope from the GitHub Releases tag `tabbi-stable` or `tabbi-beta` over HTTPS. A signed manifest binds the target, channel, runtime, SHA-256, byte count and revision to each versioned asset. The service validates a detached CMS signature on download and again under a file lock before use. Release binaries contain the public certificate. The signing key stays outside the application. The local transaction uses Windows DPAPI for rollback metadata and settings.

The signed layout 2 keeps the full application in the legacy files group at the version tag. Older clients see only that update. New clients also read the components group, whose versioned files and signatures live at the channel tag. Both editions still accept layout 1. Select the Beta channel and update the application to migrate from beta.1.

The updater waits for the application and daemon to close. Success requires a status response and a rendered WebView in the newly started process. Protection assumes an intact application, trusted publisher and uncompromised Windows account. An attacker running as the same user can replace local software. CMS signing is separate from Windows Authenticode.

Developers should read the [build guide](../CONTRIBUTING.md) and [release checklist](PUBLISH.ru.md).

# Security and recovery

Report a suspected vulnerability through [private vulnerability reporting](https://github.com/xsytys/Tabbi/security/advisories/new). Include the exact version, edition, impact and minimal steps in an isolated profile. Leave out credentials, signing keys, private DLLs and pen traces. Allow time for investigation before disclosing details. The latest preview is the maintenance target. No response deadline is guaranteed.

## Controlling input

Tabbi runs as the signed-in user without a kernel driver. Keep it at normal integrity. [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) can be blocked across integrity levels. Output uses the Windows APIs described in [input behavior](docs/INPUT.md). Pause from the tray, unplug the tablet or run `tabbi-cli.exe pause` if input behaves unexpectedly. A forced exit can leave a button held. Review imported bindings before enabling output.

## Trust and privacy

OTD DLLs run code with the permissions of your account in a separate process. Only approve code you trust. Revocation prevents later loads. Stop the running host and review your settings after revoking trust. Data-only filters have a restricted API. Store Portable in a private local folder. See the [threat model](docs/THREAT_MODEL.md) for boundaries and residual risks.

Tabbi sends no telemetry. Update checks and catalog synchronization contact GitHub and can be disabled. WebView2 is an independent Microsoft runtime. Diagnostics omit settings, recent messages, device and monitor names and raw pen coordinates. Review exported measurements before sharing. Local logs, profile files and HID captures can contain paths, application names, device details, bindings and handwriting.

## Updates and incident response

[Update recovery](docs/UPDATING.md) uses a pinned CMS certificate, detached signatures, SHA-256, protected rollback data and a startup check. Do not install the publisher certificate into the Windows trust store. Check the [release guide](docs/PUBLISH.ru.md) for publisher operations. No production private key belongs in this repository.

If a signing identity may be compromised, suspend publication, disable automated checks, preserve evidence and notify users through independent channels. Revoke access to the release environment and rotate exposed credentials. An embedded certificate pin does not consult an online revocation list. A compromised key cannot safely authenticate its own replacement. Distribute a verified fresh installer with a new pin using independent provenance. For a planned rotation qualify a transition build signed with the still-trusted key before expiry. Test both editions and channels before retiring any endpoint.

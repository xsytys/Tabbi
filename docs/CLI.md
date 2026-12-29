# tabbi-cli.exe

Run `conflicts` for a local process-name check. `catalog-install FILE.p7m` and `catalog-rollback` operate offline. See [update guide](UPDATING.md) or [инструкция на русском](UPDATES.md).

Use setdisplayarea NAME W H X Y [ANGLE] for a center in physical pixels and clockwise degrees. The getareas JSON preserves upper-left rectangle coordinates for compatibility. The log command returns timestamped control events.

Use start for a detached daemon or daemon to stay in the foreground. stop and quit request orderly shutdown. status, detect, models, listdisplays, listoutputmodes, listfilters, listpresets, log, diag, getallsettings and getdiagnostics report state. enable and pause persist output state. profile NAME or applypreset NAME selects an existing Tabbi profile.

validate FILE converts settings without applying them. import FILE and loadsettings FILE replace settings with output disabled. export [FILE] and savesettings [FILE] use Tabbi v1 JSON. File exports do not overwrite existing files. See DEVICES.md for validate-device, record and replay. The stress command runs an offline parser and mapping benchmark. The safe-mode command disables output and extensions. Starting daemon --safe-mode uses a temporary safe configuration.

Use an existing profile name or the model name assigned to a profile as the first argument of the following commands. Numeric arguments use a decimal point. Area X/Y arguments are centres for compatibility. The GUI also shows centers. The saved JSON uses the upper-left corner. For example, a width of 70 mm with center X of 45 mm gives a stored X of 10 mm. See [Mapping](GUIDE.md#map).

```text
getareas | getoutputmode | getsensitivity | getbindings | getfilters | getmiscsettings
settabletarea PROFILE WIDTH HEIGHT X Y [ANGLE]
setdisplayarea PROFILE WIDTH HEIGHT X Y [ANGLE]
maptodisplayindex PROFILE ZERO_BASED_INDEX
setsensitivity PROFILE X Y [ANGLE]
setresettime PROFILE MILLISECONDS
setoutputmode PROFILE absolute|relative|ink
settipbinding PROFILE ACTION PERCENT
setpenbinding PROFILE ACTION INDEX
setauxbinding PROFILE ACTION INDEX
setenableclipping PROFILE true|false
setenablearealimiting PROFILE true|false
setlockaspectratio PROFILE true|false
enabletabletfilters PROFILE
disabletabletfilters PROFILE
resettabletfilters PROFILE
```

Actions include left, right, middle, back, forward, an empty string, or key:65 for VK A. Indices start at zero. Filter switches apply to the whole profile chain. These commands do not accept OTD plugin paths or provide an OTD RPC server. Use Filters in the GUI to manage [original DLLs](guide/PLUGINS.md) and [SDK programs](SDK.md).

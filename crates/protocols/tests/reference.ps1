# Compile only the original report decoders, without the OTD daemon or device access.
param([switch]$Benchmark)
$ErrorActionPreference = 'Stop'
$root = if ($env:TABBI_OTD_REF) { $env:TABBI_OTD_REF } else { Join-Path $PSScriptRoot '../../../.tools/otd' }
$pin = 'f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6'
if ((git -C $root rev-parse HEAD) -ne $pin) { throw "Expected OTD v0.6.8.1 at $root" }
$paths = 'OpenTabletDriver.Configurations/Parsers','OpenTabletDriver.Plugin/Tablet'
$dirty = git -C $root status --porcelain --untracked-files=all -- $paths
if ($LASTEXITCODE -ne 0 -or $dirty) { throw 'OTD reference tree is dirty' }
$files = git -C $root ls-files -- $paths
if ($LASTEXITCODE -ne 0) { throw 'Unable to list reference sources' }
$sources = foreach ($file in $files) {
    if ($file -match '^OpenTabletDriver.Configurations/Parsers/.+\.cs$|^OpenTabletDriver.Plugin/Tablet/(.*Report.*|Touch/.+|ByteExtensions|ToolType)\.cs$') {
        Join-Path $root $file
    }
}
if ($Benchmark) { $sources += Join-Path $PSScriptRoot '../benches/Reference.cs' }
Add-Type -Path $sources -CompilerOptions '/nullable:enable','/unsafe','/optimize+'

function Convert-ButtonsToMask([bool[]] $Buttons) {
    $mask=0L
    for ($i=0; $i -lt $Buttons.Length; $i++) {
        if ($Buttons[$i]) { $mask = $mask -bor (1L -shl $i) }
    }
    return $mask
}

# One line per sample. Independent parsers keep the differential check stateless.
while ($null -ne ($line=[Console]::ReadLine())) {
    $name,$hex,$batch,$count = $line.Split(' ')
    $type = [type]$name
    if (-not $type.FullName.StartsWith('OpenTabletDriver.') -or -not $type.Name.Contains('ReportParser')) {
        throw 'Unexpected type'
    }
    $parser = [Activator]::CreateInstance($type)
    if ($Benchmark) {
        [TabbiReference]::Measure($parser, [Convert]::FromHexString($hex), [int]$batch, [int]$count)
        continue
    }
    $r = $parser.Parse([Convert]::FromHexString($hex))
    if ($batch) {
        $extra = switch ($batch) {
            'mouse' {
                "$([int]$r.Position.X) $([int]$r.Position.Y) $(Convert-ButtonsToMask $r.MouseButtons) $([int]$r.Scroll.Y)"
            }
            'touch' {
                $points = foreach ($point in $r.Touches) {
                    if ($null -ne $point) { "$($point.TouchID),$([int]$point.Position.X),$([int]$point.Position.Y)" }
                }
                $points -join ' '
            }
            'tool' { "$($r.Serial) $($r.RawToolID) $([int]$r.Eraser)" }
            'proximity' { "$([int]$r.NearProximity) $($r.HoverDistance)" }
            'rotation' { "$($r.Rotation)" }
            'ring' { "$($r.AnalogPositions[0])" }
            'wheel2' { "$($r.AnalogDeltas[1])" }
            default { throw 'Unknown channel' }
        }
        [Console]::WriteLine($extra)
        continue
    }
    $wheel = 0
    if ($r -is [OpenTabletDriver.Plugin.Tablet.IRelativeAnalogReport]) { $wheel=$r.AnalogDeltas[0] }
    $keys = '-'
    if ($r -is [OpenTabletDriver.Plugin.Tablet.IAuxReport]) {
        $keys = Convert-ButtonsToMask $r.AuxButtons
        if ($r -is [OpenTabletDriver.Plugin.Tablet.Wheel.IWheelButtonReport] -and $r.WheelButtons[0][0]) {
            $keys = $keys -bor (1L -shl $r.AuxButtons.Length)
        }
    }
    if ($r -is [OpenTabletDriver.Plugin.Tablet.ITabletReport]) {
        $side = Convert-ButtonsToMask $r.PenButtons
        $tilt = '-'
        if ($r -is [OpenTabletDriver.Plugin.Tablet.ITiltReport]) {
            $tilt = "$([int]$r.Tilt.X),$([int]$r.Tilt.Y)"
        }
        $eraser = [int]($r -is [OpenTabletDriver.Plugin.Tablet.IEraserReport] -and $r.Eraser)
        [Console]::WriteLine("P $([int]$r.Position.X) $([int]$r.Position.Y) $($r.Pressure) $side $eraser $tilt $keys $wheel")
    } elseif ($r -is [OpenTabletDriver.Plugin.Tablet.OutOfRangeReport]) {
        [Console]::WriteLine('Out')
    } elseif ($keys -ne '-') {
        [Console]::WriteLine("A $keys $wheel")
    } elseif ($r -is [OpenTabletDriver.Plugin.Tablet.IRelativeAnalogReport]) {
        [Console]::WriteLine("A 0 $wheel")
    } else {
        [Console]::WriteLine('-')
    }
}

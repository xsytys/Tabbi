param(
 [ValidateRange(1,3600)][int]$Seconds=15,
 [ValidateRange(1,100)][int]$Iterations=20,
 [string]$Binary='target/release/tabbi-cli.exe',
 [ValidateRange(0,100000)][int]$Polls=0,
 [string]$PollBinary='target/release/examples/poll.exe'
)
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
$dir=Join-Path $PWD ("build\measure-"+[guid]::NewGuid().ToString("N"))
New-Item $dir -ItemType Directory | Out-Null
New-Item "$dir\portable.flag" -ItemType File | Out-Null
$exe=Join-Path $dir tabbi-cli.exe
Copy-Item $Binary $exe
if($Polls){Copy-Item -LiteralPath $PollBinary -Destination (Join-Path $dir poll.exe)}
$times=for($i=0;$i -lt $Iterations;$i++){
  $sw=[Diagnostics.Stopwatch]::StartNew()
  $app=Start-Process -WindowStyle Hidden $exe -ArgumentList daemon -PassThru
  try {
    do {
      $view= & $exe status 2>$null
      if($LASTEXITCODE -eq 0){break}
      if($sw.ElapsedMilliseconds -gt 10000){throw 'Daemon startup'}
      Start-Sleep -Milliseconds 5
    } while($true)
    $sw.Stop()
    $sw.Elapsed.TotalMilliseconds
    if($i -eq $Iterations-1){
      $s=$view | ConvertFrom-Json
      $app.Refresh()
      $cpu=$app.TotalProcessorTime.TotalMilliseconds
      Start-Sleep -Seconds $Seconds
      $app.Refresh()
      $idle=($app.TotalProcessorTime.TotalMilliseconds-$cpu)/(10*$Seconds)
      $rss=$app.WorkingSet64/1MB
      $private=$app.PrivateMemorySize64/1MB
      if($Polls){
        $cpu=$app.TotalProcessorTime.TotalMilliseconds
        $pollTime=[Diagnostics.Stopwatch]::StartNew()
        $sizes=(& "$dir\poll.exe" $Polls) -split ' '
        if($LASTEXITCODE){throw 'Polling benchmark'}
        $pollTime.Stop()
        $app.Refresh()
        $pollCpu=$app.TotalProcessorTime.TotalMilliseconds-$cpu
        $pollPrivate=$app.PrivateMemorySize64/1MB
        $pollRss=$app.WorkingSet64/1MB
      }
    }
  } finally {
    if(!$app.HasExited){ & $exe stop | Out-Null; if(!$app.WaitForExit(3000)){throw 'Daemon stop'} }
  }
}
$times=$times | Sort-Object
[pscustomobject]@{
  iterations=$Iterations;mean_ms=[Math]::Round(($times | Measure-Object -Average).Average,2)
  p95_ms=[Math]::Round($times[[Math]::Ceiling($Iterations*0.95)-1],2)
  p99_ms=[Math]::Round($times[[Math]::Ceiling($Iterations*0.99)-1],2)
  idle_seconds=$Seconds;cpu_one_core_percent=[Math]::Round($idle,3)
  working_set_MiB=[Math]::Round($rss,2);private_MiB=[Math]::Round($private,2)
  hid_count=$s.hid_count;tablet_count=$s.devices.Count
  polls=$Polls
  full_bytes=if($Polls){$sizes[0]}
  poll_bytes=if($Polls){$sizes[1]}
  poll_wall_ms=if($Polls){[Math]::Round($pollTime.Elapsed.TotalMilliseconds,2)}
  poll_cpu_ms=if($Polls){$pollCpu}
  poll_private_MiB=if($Polls){[Math]::Round($pollPrivate,2)}
  poll_working_set_MiB=if($Polls){[Math]::Round($pollRss,2)}
}

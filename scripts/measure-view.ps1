param([Parameter(Mandatory)][string]$Portable)
$ErrorActionPreference='Stop'
$root=Join-Path (Split-Path $PSScriptRoot) ('build\view-'+[guid]::NewGuid().ToString('N'))
Expand-Archive -LiteralPath $Portable -DestinationPath $root
if((Test-Path "$root\data") -or !(Test-Path "$root\portable.flag")){throw 'Clean portable package required'}
if(!('TabbiViewTest' -as [type])){
 Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TabbiViewTest {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]
 public static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll")]
 public static extern bool PostMessage(IntPtr hwnd,uint msg,UIntPtr w,IntPtr l);
}
"@
}
$app=Start-Process -WindowStyle Hidden -FilePath "$root\Tabbi.exe" -PassThru
try{
 foreach($step in 'loaded','closed'){
  Start-Sleep -Seconds 3
  if($step -eq 'closed'){
   $wait=[Diagnostics.Stopwatch]::StartNew()
   while((Get-Process -Id $view[0].ProcessId -ErrorAction SilentlyContinue) -and $wait.Elapsed.TotalSeconds -lt 9){Start-Sleep -Milliseconds 250}
  }
  $view=@(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object {$_.CommandLine -and $_.CommandLine.Contains("$root\data\WebView")})
  $state=& "$root\tabbi-cli.exe" status | ConvertFrom-Json
  if(!$state.running -or $state.config.enabled -or $app.HasExited){throw 'Daemon or tray state'}
  if(($step -eq 'loaded' -and !$view.Count) -or ($step -eq 'closed' -and $view.Count)){throw 'WebView lifetime'}
  $app.Refresh()
  [pscustomobject]@{state=$step;host_private_MiB=[math]::Round($app.PrivateMemorySize64/1MB,2);webview_count=$view.Count;webview_private_MiB=[math]::Round(($view | Measure-Object PrivatePageCount -Sum).Sum/1MB,2)}
  if($step -eq 'loaded'){
   $hwnd=[TabbiViewTest]::FindWindow("Tabbi-$root\data","Tabbi")
   if($hwnd -eq [IntPtr]::Zero -or ![TabbiViewTest]::PostMessage($hwnd,0x10,0,0)){throw 'Closing isolated view failed'}
  }
 }
}finally{
 Start-Process -WindowStyle Hidden -FilePath "$root\Tabbi.exe" -ArgumentList '--exit' -Wait
 if(!$app.WaitForExit(6000)){throw 'Tray exit timeout'}
}

param(
 [Parameter(Mandatory)][string]$Baseline,
 [Parameter(Mandatory)][string]$Candidate,
 [ValidateRange(1,21)][int]$Rounds=5,
 [ValidateRange(1,12)][int]$Load=8
)
$ErrorActionPreference='Stop'
$bins=@{old=(Resolve-Path $Baseline).Path;new=(Resolve-Path $Candidate).Path}
$dir=Join-Path (Split-Path $PSScriptRoot) ("build\pairs-"+[guid]::NewGuid().ToString("N"))
New-Item $dir -ItemType Directory | Out-Null
Write-Host $dir
$original=$env:TABBI_BENCH_LOAD
$rows=try {
 foreach($threads in 0,$Load){
  $env:TABBI_BENCH_LOAD="$threads"
  for($i=0;$i -lt $Rounds;$i++){
   $order=if($i%2){'new','old'}else{'old','new'}
   foreach($version in $order){
    $path=Join-Path $dir "$threads-$i-$version"
    $proc=Start-Process -WindowStyle Hidden -FilePath $bins[$version] -ArgumentList '--bench' -Wait -PassThru -RedirectStandardOutput "$path.csv" -RedirectStandardError "$path.log"
    if($proc.ExitCode){throw "Benchmark failed $path"}
    foreach($row in Import-Csv "$path.csv"){
     if($row.case -like 'worker-*' -and ($row.outputs -ne $row.packets -or $row.allocations -ne '0')){throw "Output or allocation regression $path"}
     $row | Add-Member load $threads
     $row | Add-Member version $version -PassThru
    }
   }
   $prior=Get-Content "$dir\$threads-$i-old.log" | Where-Object {$_ -like 'motion,*'}
   $current=Get-Content "$dir\$threads-$i-new.log" | Where-Object {$_ -like 'motion,*'}
   if(!$prior -or !$current -or ($prior | Where-Object {$_ -notin $current})){throw 'Motion regression'}
  }
 }
} finally {$env:TABBI_BENCH_LOAD=$original}
foreach($g in ($rows | Where-Object case -like 'worker-*' | Group-Object -Property { $_.case.Replace('worker-osu','worker-absolute') },batch)){
 if(($g.Group.checksum | Sort-Object -Unique).Count -ne 1){throw "Coordinate regression $($g.Name)"}
}
$summary=foreach($g in $rows | Group-Object -Property load,version,case,batch){
 $a=$g.Group[0]
 $out=[ordered]@{load=$a.load;version=$a.version;case=$a.case;batch=$a.batch}
 foreach($key in 'mean','p50','p95','p99','p999','sd'){
  $values=@($g.Group | ForEach-Object {[double]$_.$key} | Sort-Object)
  $out[$key]=$values[[int][Math]::Floor($values.Count/2)]
 }
 [pscustomobject]$out
}
$summary | Export-Csv "$dir\summary.csv" -NoTypeInformation
$summary | Where-Object {$_.case -in 'worker-absolute','worker-osu' -and $_.batch -eq '128'} | Format-Table

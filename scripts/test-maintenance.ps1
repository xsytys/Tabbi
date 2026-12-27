# Fresh portable copy with output, automatic checks and hotkeys disabled.
param([string]$LegacyPortable)
$ErrorActionPreference='Stop'
$base=Split-Path $PSScriptRoot
$folder=Join-Path $base ("build\maintenance-"+[guid]::NewGuid().ToString("N"))
$root=Join-Path $folder 'portable'
$data=Join-Path $root 'data'
$work=Join-Path $data 'updates'
$payload=Join-Path $folder 'release'
New-Item $work,"$root\licenses","$payload\licenses" -ItemType Directory -Force | Out-Null
$service="$root\Tabbi.Service.exe"
Copy-Item "$base/build/service/Tabbi.Service.exe" -Destination $service
Copy-Item "$base/target/release/Tabbi.exe" -Destination "$root/Tabbi.exe"
Copy-Item "$base/target/release/tabbi-cli.exe","$base/NOTICE.md","$base/LICENSE","$base/README.md","$base/README.ru.md" -Destination $root
Set-Content "$root/licenses/notice.txt" 'fixture'
Set-Content "$root/Tabbi-source.zip" 'fixture'
$loader=Get-ChildItem "$base/target/release/build" -Recurse -Filter WebView2Loader.dll | Where-Object {$_.Directory.Name -eq 'x64' -and (Get-FileHash $_.FullName).Hash -eq '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'} | Select-Object -First 1
if(!$loader){throw 'Missing loader'}
Copy-Item $loader.FullName "$root/WebView2Loader.dll"
New-Item "$root/portable.flag" -ItemType File |Out-Null
Set-Content "$data/settings.json" '{"marker":42,"version":1,"active":"Test","profiles":[{"name":"Test"}],"language":"en","theme":"system","advanced":false,"auto_profile":false,"welcome":false,"enabled":false,"hotkeys":false,"updates":{"auto":false,"sync":false}}'
foreach($f in Get-ChildItem $root -File){Copy-Item -LiteralPath $f.FullName -Destination $payload}
Copy-Item "$root/licenses/notice.txt" "$payload/licenses"
Set-Content "$payload/NOTICE.md" 'upgraded'
$old=(Get-FileHash "$root/NOTICE.md").Hash
$zip="$folder/update.zip"
[IO.Compression.ZipFile]::CreateFromDirectory($payload,$zip)
$key=[Security.Cryptography.RSA]::Create(2048)
try{
 $req=[Security.Cryptography.X509Certificates.CertificateRequest]::new('CN=Tabbi test only',$key,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
 $cert=$req.CreateSelfSigned([DateTimeOffset]::UtcNow.AddMinutes(-5),[DateTimeOffset]::UtcNow.AddHours(1))
 [IO.File]::WriteAllBytes("$data/publisher.cer",$cert.RawData)
 Set-Content "$folder/filters.json" '[{"api":1,"id":"example","version":1,"steps":[{"damp":0.2}]}]' -Encoding utf8NoBOM
 Set-Content "$folder/locales.json" '{"en":{"home":"Home"}}' -Encoding utf8NoBOM
 $files=@{}
 foreach($k in 'app','filters','locales','plugins','core','host','catalog'){
    $f=if($k -eq 'app'){$zip}elseif($k -eq 'plugins'){"$base/ui/official.json"}elseif($k -eq 'catalog'){
        $m=Get-Content "$base/devices/Wacom/CTL-472.json" -Raw|ConvertFrom-Json
        foreach($id in $m.DigitizerIdentifiers){$id.PSObject.Properties.Remove('FeatureInitReport')}
        $m.Name="Tabbi read-only fixture"
        @{format='Tabbi.catalog.1';revision=1;models=@($m)}|ConvertTo-Json -Depth 20|Set-Content "$folder/model.json" -Encoding utf8NoBOM
        & "$PSScriptRoot/sign-catalog.ps1" -Certificate $cert -Json "$folder/model.json" -Destination "$folder/model.p7m"
        "$folder/model.p7m"
    }elseif($k -in 'core','host'){
        $binary=if($k -eq 'core'){'tabbi-cli.exe'}else{'Tabbi.Service.exe'}
        New-Item "$folder/$k/licenses" -ItemType Directory -Force|Out-Null
        Copy-Item "$root/$binary" "$folder/$k/$binary"
        # A PE overlay distinguishes the new test file without changing code.
        [IO.File]::AppendAllText("$folder/$k/$binary","tabbi-fixture")
        & "$PSScriptRoot/binary-proof.ps1" -Certificate $cert -Version '1.0.1' -Component $k -Binary "$folder/$k/$binary" -Destination "$folder/$k/licenses/Tabbi-$k.txt"
        [IO.Compression.ZipFile]::CreateFromDirectory("$folder/$k","$folder/$k.zip")
        "$folder/$k.zip"
    }else{"$folder/$k.json"}
    $hash=(Get-FileHash $f).Hash
    $files[$k]=@{name=(Split-Path $f -Leaf);sha256=$hash;revision=1;size=(Get-Item $f).Length}
    Copy-Item $f "$work/$hash.package"
    & "$PSScriptRoot/sign-catalog.ps1" -Certificate $cert -Json $f -Destination "$work/$hash.package.p7s" -Detached
 }
 @{format='Tabbi.release.1';protocol=1;target='win-x64';channel='stable';version='1.0.1';notes='test';files=$files}|ConvertTo-Json -Depth 6 |Set-Content "$folder/release.json" -Encoding utf8NoBOM
 & "$PSScriptRoot/sign-catalog.ps1" -Certificate $cert -Json "$folder/release.json" -Destination "$work/stable.p7m"
 function Invoke-TabbiMaintenanceTest([string]$op,[string]$component){
    $json=@{op=$op;channel='stable';installed="1.0.0";component=$component;confirm=$true}|ConvertTo-Json -Compress
    $psi=[Diagnostics.ProcessStartInfo]::new($service)
    $psi.UseShellExecute=$false
    $psi.CreateNoWindow=$true
    $psi.RedirectStandardInput=$true
    $psi.RedirectStandardOutput=$true
    $psi.ArgumentList.Add($root)
    $psi.ArgumentList.Add($data)
    $proc=[Diagnostics.Process]::Start($psi)
    $proc.StandardInput.WriteLine($json)
    $proc.StandardInput.Close()
    if(!$proc.WaitForExit(30000) -or $proc.ExitCode){throw "Service $op failed"}
    $read=if($legacyLaunch){$proc.StandardOutput.ReadLineAsync()}else{$proc.StandardOutput.ReadToEndAsync()}
    if(!$read.Wait(4000)){throw "Inherited RPC pipe $component"}
    $reply=($read.Result -split "\n"|Where-Object { $_.Trim() }|ConvertFrom-Json|Where-Object result).result
    $proc.Dispose()
    if($component -in 'app','core','host'){
        if(!$reply.restarting){throw 'Restart not requested'}
        # A legacy restart temporarily hides pending. Wait for the installer to
        # release its lock before sending --exit to the verified GUI.
        for($i=0;$i -lt 600;$i++){
            Start-Sleep -Milliseconds 100
            if(Test-Path "$root/.tabbi-update/pending"){continue}
            try{
                $guard=[IO.File]::Open("$root/.tabbi-update/commit.lock",'Open','Read','None')
                $guard.Dispose()
                break
            }catch [IO.IOException]{continue}
        }
        if($i -ge 600 -or (Test-Path "$root/.tabbi-update/pending")){throw 'Commit timeout'}
        if($legacyLaunch -or $op -eq 'recover' -or (Test-Path "$data/update-error.json")){Start-Sleep -Seconds 3}
        Start-Process -WindowStyle Hidden -FilePath "$root/Tabbi.exe" -ArgumentList '--exit' -Wait
        for($i=0;$i -lt 100 -and (Get-Process -Name 'Tabbi','tabbi-cli' -ErrorAction SilentlyContinue|Where-Object {$_.Path -like "$root\*"});$i++){Start-Sleep -Milliseconds 100}
        if((Test-Path "$data/update-error.json") -and !$failureExpected){throw (Get-Content "$data/update-error.json" -Raw)}
        $marker="$root/.tabbi-update/previous"
        $staged="$root/.tabbi-update/$(Get-Content $marker -First 1)/new/Tabbi.Service.exe"
        for($i=0;$i -lt 100 -and (Test-Path $staged);$i++){Start-Sleep -Milliseconds 100}
        if(Test-Path $staged){throw 'Staging cleanup'}
    }elseif($reply.installed -ne $component -or !(Test-Path $(switch($component){'plugins'{"$data/otd/catalog.json"} 'catalog'{"$data/catalog.p7m"} default{"$data/$component.bundle"}}))){throw "Missing $component"}
 }
 Invoke-TabbiMaintenanceTest apply locales
 Invoke-TabbiMaintenanceTest apply filters
 Invoke-TabbiMaintenanceTest apply plugins
 Invoke-TabbiMaintenanceTest apply catalog
 foreach($k in 'core','host'){
    $binary=if($k -eq 'core'){'tabbi-cli.exe'}else{'Tabbi.Service.exe'}
    $digest=(Get-FileHash "$root/$binary").Hash
    Invoke-TabbiMaintenanceTest apply $k
    if((Get-FileHash "$root/$binary").Hash -eq $digest){throw "No change in $k"}
    if($k -eq 'host'){
       $id=Get-Content "$root/.tabbi-update/previous" -First 1
       Set-Content "$root/.tabbi-update/pending" -Value $id -NoNewline -Encoding ascii
       Invoke-TabbiMaintenanceTest recover $k
    }else{
       Invoke-TabbiMaintenanceTest rollback $k
    }
    if((Get-FileHash "$root/$binary").Hash -ne $digest){throw "Rollback $k"}
 }
 Invoke-TabbiMaintenanceTest apply app
 if((Get-Content "$root/NOTICE.md" -First 1) -ne 'upgraded'){throw 'Apply failed'}
 Invoke-TabbiMaintenanceTest rollback app
 if((Get-FileHash "$root/NOTICE.md").Hash -ne $old -or (Get-Content "$data/settings.json"|ConvertFrom-Json).marker -ne 42){throw 'Rollback failed'}
 # Replace only the isolated fixture's GUI with a non-GUI CLI. Its missing handshake must cause rollback.
 $failureExpected=$true
 Copy-Item "$base/target/release/tabbi-cli.exe" "$payload/Tabbi.exe" -Force
 $bad="$folder/bad.zip"
 [IO.Compression.ZipFile]::CreateFromDirectory($payload,$bad)
 $digest=(Get-FileHash $bad).Hash
 $files.app=@{name='bad.zip';sha256=$digest;revision=2;size=(Get-Item $bad).Length}
 Copy-Item $bad "$work/$digest.package"
 & "$PSScriptRoot/sign-catalog.ps1" -Certificate $cert -Json $bad -Destination "$work/$digest.package.p7s" -Detached
 @{format='Tabbi.release.1';protocol=1;target='win-x64';channel='stable';version='1.0.2';notes='failure';files=$files}|ConvertTo-Json -Depth 6 |Set-Content "$folder/bad.json" -Encoding utf8NoBOM
 & "$PSScriptRoot/sign-catalog.ps1" -Certificate $cert -Json "$folder/bad.json" -Destination "$folder/bad.p7m"
 Copy-Item "$folder/bad.p7m" "$work/stable.p7m" -Force
 Invoke-TabbiMaintenanceTest apply app
 if(!(Test-Path "$data/update-error.json") -or (Get-FileHash "$root/NOTICE.md").Hash -ne $old -or (Get-Content "$data/settings.json"|ConvertFrom-Json).marker -ne 42){throw 'Automatic rollback failed'}
 if($LegacyPortable){
    # The old unsigned developer preview trusts the temporary test certificate in its own empty data folder.
    if((Get-FileHash -LiteralPath $LegacyPortable).Hash -ne '2F40170CF84EEB2B8AAFF3B948E953CE0E241756B6F68E6CE49D7B48DD848A71'){throw 'Unexpected legacy test input'}
    $failureExpected=$false
    $root="$folder/legacy"
    [IO.Compression.ZipFile]::ExtractToDirectory((Resolve-Path -LiteralPath $LegacyPortable).Path,$root)
    if(!(Test-Path "$root/portable.flag") -or (Test-Path "$root/data")){throw 'Not a clean portable archive'}
    $service="$root/Tabbi.Service.exe"
    $original=(Get-FileHash $service).Hash
    $data="$root/data"
    $work="$data/updates"
    [void][IO.Directory]::CreateDirectory($work)
    Copy-Item "$folder/portable/data/settings.json","$folder/portable/data/publisher.cer" $data
    $settings=(Get-FileHash "$data/settings.json").Hash
    $appHash=(Get-FileHash $zip).Hash
    Copy-Item $zip "$work/$appHash.package"
    & "$PSScriptRoot/sign-catalog.ps1" -Certificate $cert -Json "$folder/release.json" -Destination "$work/stable.p7m"
    $legacyLaunch=$true
    Invoke-TabbiMaintenanceTest apply app
    if((Get-FileHash $service).Hash -ne (Get-FileHash "$base/build/service/Tabbi.Service.exe").Hash){throw 'Legacy upgrade failed'}
    $legacyLaunch=$false
    Invoke-TabbiMaintenanceTest rollback app
    if((Get-FileHash $service).Hash -ne $original -or (Get-FileHash "$data/settings.json").Hash -ne $settings){throw 'Legacy rollback failed'}
    & "$PSScriptRoot/verify-install.ps1" -Folder $root -Portable $LegacyPortable -Sha256 (Get-FileHash $LegacyPortable).Hash |Out-Null
    'Legacy 1.0.0 upgrade, rollback, binary and settings checks passed'
 }
 'CMS release, host, core, catalog, plugins, locales, filters, application commit, restart handoff and rollback passed'
}finally{$key.Dispose()}

#requires -Version 5.1
[CmdletBinding()]
param([string]$PackageDirectory,[ValidateSet('Auto','Gitee','GitHub')][string]$Source='Auto',
 [switch]$VerifyOnly,[switch]$Silent)
$ErrorActionPreference='Stop'
if(![Environment]::Is64BitOperatingSystem -or [Environment]::OSVersion.Version.Build -lt 22000){
 throw 'Windows 11 x64 required.'
}
$online=[string]::IsNullOrWhiteSpace($PackageDirectory)
if($online){
 $PackageDirectory=Join-Path $env:TEMP ('YOLO-Desktop-'+[guid]::NewGuid().ToString('N'))
 New-Item -ItemType Directory -Path $PackageDirectory|Out-Null
 $feeds=[ordered]@{
  GitHub='https://github.com/cyancity/yolo-desktop/releases/latest/download/update.txt'
  Gitee='https://gitee.com/santangai_0/yolo-desktop/releases/download/latest/update.txt'
 }
 $sources=if($Source -eq 'Auto'){@('GitHub','Gitee')}else{@($Source)}
 foreach($site in $sources){
  try{
   Invoke-WebRequest -UseBasicParsing ($feeds[$site] + "?channel=stable&ts=" + [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()) -OutFile "$PackageDirectory/update.txt" -TimeoutSec 15
   if([IO.File]::ReadAllText("$PackageDirectory\update.txt").Trim() -cnotmatch '^\d+\.\d+\.\d+ [A-F0-9]{64} [a-zA-Z0-9+/]+=*$'){throw 'Invalid manifest response'}
   break
  }catch{if($site -eq $sources[-1]){throw}}
 }
}
$dir=(Resolve-Path -LiteralPath $PackageDirectory).Path
$manifest=[IO.File]::ReadAllText("$dir\update.txt").Trim()
if($manifest -cnotmatch '^(\d+\.\d+\.\d+) ([A-F0-9]{64}) ([A-Za-z0-9+/]+=*)$'){throw 'Invalid update manifest'}
$version=$Matches[1];$sha=$Matches[2];$signature=[Convert]::FromBase64String($Matches[3])
$key=New-Object Security.Cryptography.RSACryptoServiceProvider
try{
 $key.PersistKeyInCsp=$false
 $key.FromXmlString([IO.File]::ReadAllText("$PSScriptRoot\launcher\public.xml"))
 if(!$key.VerifyData([Text.Encoding]::ASCII.GetBytes("$version $sha"),'SHA256',$signature)){throw 'Signature rejected'}
}finally{$key.Dispose()}
$setup=Join-Path $dir 'YOLO-Desktop.exe'
if($online){
 foreach($mirror in (@($site)+@($sources|Where-Object {$_ -ne $site}))){
  $release=$feeds[$mirror].Split([string[]]@('/releases/'),[StringSplitOptions]::None)[0]
  try{
   Invoke-WebRequest -UseBasicParsing "$release/releases/download/v$version/YOLO-Desktop.exe" -OutFile $setup -TimeoutSec 120
   if((Get-FileHash -LiteralPath $setup).Hash -cne $sha){throw 'Installer SHA-256 mismatch'}
   break
  }catch{if($Source -ne 'Auto' -or $mirror -ne $site){throw}}
 }
}
if((Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash -cne $sha){throw 'Installer SHA-256 mismatch'}
Write-Host "Verified YOLO Desktop $version $sha"
if($VerifyOnly){return}
$installed="$env:LOCALAPPDATA\YoloDesktop\app\version.txt"
if((Test-Path $installed) -and ([version](Get-Content $installed -Raw).Trim() -gt [version]$version)){throw 'Refusing downgrade'}
if(!$Silent){Start-Process -FilePath $setup;return}
foreach($p in Get-Process topbar,StageManagerForWindows,DeskFold -ErrorAction SilentlyContinue){
 if(!$p.HasExited -and $p.Path -ne "$env:LOCALAPPDATA\YoloDesktop\app\$($p.Name).exe"){throw "Existing $($p.Name) detected. Use interactive install."}
}
$process=Start-Process -FilePath $setup -ArgumentList '/S' -WindowStyle Hidden -PassThru
if(!$process.WaitForExit(120000) -or $process.ExitCode -ne 0 -or !(Test-Path $installed) -or (Get-Content $installed -Raw).Trim() -ne $version){throw 'Installation did not complete'}
Write-Host "Installed YOLO Desktop $version"

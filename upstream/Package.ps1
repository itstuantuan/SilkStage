#requires -Version 7.3
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Bin,[string]$Maker='makensis.exe',[string]$OutDir="$PSScriptRoot/dist")
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$true
$bin=(Resolve-Path $Bin).Path
Push-Location $PSScriptRoot
try{
 $ver=(Get-Content VERSION -Raw).Trim()
 & ./Check-Defaults.ps1
 $island=[IO.File]::ReadAllText("$PSScriptRoot/config/WinRust/Island/profile.ini")
 [IO.File]::WriteAllText("$bin/lyrics-opt-in.ini",$island.Replace('lrclib=0','lrclib=1'))
 if($ver -notmatch '^\d+\.\d+\.\d+$'){throw 'Invalid VERSION'}
 New-Item -Force -ItemType Directory -Path $OutDir|Out-Null
 $out=(Resolve-Path $OutDir).Path
 Set-Content "$bin/version.txt" $ver -Encoding ascii
 $csc="$env:windir/Microsoft.NET/Framework64/v4.0.30319/csc.exe"
 & $csc /nologo /target:winexe /optimize+ /codepage:65001 "/out:$bin\DeskFold.exe" DeskFold\DeskFold.cs DeskFold\Glass.cs DeskFold\Motion.cs DeskFold\Drawer.cs DeskFold\Zoom.cs DeskFold\MenuGlass.cs
 & $csc /nologo /target:winexe /optimize+ /codepage:65001 "/out:$bin\DesktopControl.exe" /resource:launcher\public.xml,PublicKey launcher\Desktop.cs
 # NSIS on Windows needs a BOM for reliable non-ASCII UI strings.
 $script=Join-Path $out 'installer-utf16.nsi'
 Get-Content setup.nsi -Raw|Set-Content $script -Encoding Unicode -NoNewline
 & $Maker /V2 /NOCD "/DBIN=$bin" "/DOUT=$out" "/DVER=$ver" $script
 Remove-Item -LiteralPath $script
 $hash=(Get-FileHash "$out/YOLO-Desktop.exe").Hash
 "$hash  YOLO-Desktop.exe"|Set-Content "$out/SHA256SUMS.txt" -Encoding ascii
 Write-Host "Package $out  $hash"
}finally{Pop-Location}

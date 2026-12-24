#requires -Version 7.3
[CmdletBinding()]
param([switch]$Latest,[switch]$CheckOnly,[string]$WinSource='https://github.com/Lemxy/WinRust.git',[string]$StageSource='https://github.com/e1roy/stage-manager-for-windows.git',[string]$Maker='makensis.exe')
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$true
$repo=$PSScriptRoot
$work=Join-Path $env:TEMP ("YD-"+[guid]::NewGuid().ToString('N'))
New-Item $work -ItemType Directory|Out-Null
$bin=Join-Path $work 'bin'
New-Item $bin -ItemType Directory|Out-Null
$rust='70c5360e770ff2616b840f557eab0f437c14b1c4'
$stage='e24e80ca597dbb317bcf3b5387da81a68fe802ab'
if($Latest){
 $rust=(Invoke-RestMethod https://api.github.com/repos/Lemxy/WinRust/releases/latest).tag_name
 $stage=(Invoke-RestMethod https://api.github.com/repos/e1roy/stage-manager-for-windows/releases/latest).tag_name
 if($rust -notmatch '^v?\d+\.\d+\.\d+$' -or $stage -notmatch '^v?\d+\.\d+\.\d+$'){throw 'Review release names'}
}
function New-PatchedSource($source,$ref,$folder,$patches,$expected){
 Write-Host "Checking $ref in $folder"
 git init -q $folder
 Push-Location $folder
 try{
  git -c core.autocrlf=false fetch --quiet --depth=1 $source $ref
  git -c core.autocrlf=false checkout -q --detach FETCH_HEAD
  foreach($patch in $patches){
   $file=$patch.FullName
   Write-Host $patch.Name
   try { git apply --index --binary --whitespace=nowarn $file }
   catch {
    if(!$Latest){throw}
    git apply --reverse --check --binary $file
    Write-Host 'Already applied in upstream'
   }
  }
  $tree=git write-tree
  if(!$Latest -and $tree -ne $expected){throw "Tree mismatch $tree"}
 }finally{Pop-Location}
}
$series=Get-ChildItem "$repo/patches/winrust-main/*.patch" | Sort-Object Name
New-PatchedSource $WinSource $rust "$work/rust" $series '397e6d695f5237183ea8b8eb25bcc56fe1abff7f'
New-PatchedSource $StageSource $stage "$work/stage" @(Get-Item "$repo/patches/stage.patch","$repo/patches/stage-dialog-repaint.patch","$repo/patches/stage-qqmusic-edge.patch","$repo/patches/stage-browser-background.patch","$repo/patches/stage-browser-fallback.patch","$repo/patches/stage-depth.patch","$repo/patches/stage-restore-display.patch","$repo/patches/stage-primary-display.patch") '5ed960ef3735be598f25520d64be7253d6e3c2cb'
if($CheckOnly){return}
Push-Location "$work/rust"
try{
 $env:RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$env:USERPROFILE=USER --remap-path-prefix=$pwd=SOURCE"
 cargo build --locked --release -p topbar -p rtaskmgr-win32 -p oxid-settings
 cargo test --locked --release -p topbar -- pin_restore file_manager music_target favorites custom_island dock_wake dock_scene capsule_hide fullscreen:: liquid:: fade:: chrome_profile pinmatch native_panel dock_glass tray:: clock personal::motion system_group speaker_highlight language_highlight tray_highlight lang:: island::
 Copy-Item target/release/topbar.exe,target/release/oxid-settings.exe,target/release/rtaskmgr-win32.exe $bin
}finally{Pop-Location}
Push-Location "$work/stage/stage_mgr_go"
try{
 $env:STAGEMANAGER_DATA_DIR="$work/stage-test"
 go test ./...
 go vet ./...
 go tool mygo build
 Copy-Item build/windows-amd64/StageManagerForWindows.exe $bin
}finally{Pop-Location}
& "$repo/Package.ps1" -Bin $bin -Maker $Maker


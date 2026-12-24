param([switch]$Test)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$tc="$pwd\tools\rustup\toolchains\stable-x86_64-pc-windows-msvc"
if(Test-Path "$tc\bin\cargo.exe"){
 $env:CARGO_HOME="$pwd\tools\cargo"
 $env:Path="$tc\bin;$env:Path"
}
$vs=& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if(!$vs){throw 'Visual Studio x64 build tools required'}
$vc=(Get-ChildItem "$vs\VC\Tools\MSVC" -Directory | Sort-Object Name -Descending | Select-Object -First 1).FullName
$sdk=(Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots').KitsRoot10
$ver=(Get-ChildItem "$sdk\Lib" -Directory -Filter '10.*' | Where-Object {Test-Path "$sdk\bin\$($_.Name)\x64\rc.exe"} | Sort-Object Name | Select-Object -Last 1).Name
$env:Path="$vc\bin\Hostx64\x64;$sdk\bin\$ver\x64;$env:Path"
$env:LIB="$vc\lib\x64;$sdk\Lib\$ver\um\x64;$sdk\Lib\$ver\ucrt\x64"
$env:INCLUDE="$vc\include;$sdk\Include\$ver\um;$sdk\Include\$ver\ucrt;$sdk\Include\$ver\shared"
$env:CARGO_TARGET_DIR="$pwd\dock\msvc"
$env:RUSTFLAGS='-C target-feature=+crt-static'
$env:CARGO_PROFILE_RELEASE_LTO='false'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS='16'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL='2'
$env:CARGO_PROFILE_RELEASE_STRIP='symbols'
Push-Location dock
try{
 cargo build --release --locked -p topbar
 if($LASTEXITCODE){throw 'Rust build failed'}
 if($Test){
  cargo test --locked --release -p topbar -- silk:: custom_island:: dock_glass:: fullscreen:: native_panel dock_scene:: dock_wake:: top_menu:: dock_focus_ dock_attention_follows_tray_owner attention_marker_only_paints an_icon_update_is_reported dock_type:: roam:: second:: workarea:: menu_header_is_only_clickable_with_an_action menu_close
  if($LASTEXITCODE){throw 'Dock tests failed'}
 }
}finally{Pop-Location}
Copy-Item dist\app\SilkLaunch.exe dock\msvc\release -Force
$t=Start-Process .\dock\msvc\release\topbar.exe -ArgumentList '--silk-test' -WindowStyle Hidden -PassThru -Wait
if($t.ExitCode -ne 0){throw "Preflight failed $($t.ExitCode)"}

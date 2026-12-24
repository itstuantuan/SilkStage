param([switch]$PanelOnly)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$net="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
$csc="$net\csc.exe"
$bin="$PSScriptRoot\dist\app"
function Check-BuildResult { if($LASTEXITCODE -ne 0){throw "Build failed: $LASTEXITCODE"} }
if((Get-FileHash yolo.exe).Hash -ne '5EDCD0FF9685058001331840C91CF1A7D06F49888DFE4D8CC57FE9C92CE7C2DC'){throw 'Unexpected source archive'}
if(!(Test-Path Payload)){7z x yolo.exe -oPayload -y; Check-BuildResult}
if(!$PanelOnly){
 Push-Location engine\stage_mgr_go
 try {
  $env:GOARCH='amd64'
  $env:STAGEMANAGER_DATA_DIR="$PSScriptRoot\test-data"
  go test ./...; Check-BuildResult
  go vet ./...; Check-BuildResult
  go tool mygo build -skip-installer; Check-BuildResult
 } finally {Pop-Location}
}
New-Item -ItemType Directory -Force "$bin\defaults" | Out-Null
Copy-Item engine\stage_mgr_go\build\windows-amd64\StageManagerForWindows.exe $bin
foreach($name in 'oxid-settings.exe','rtaskmgr-win32.exe','licenses','version.txt'){
 Copy-Item "Payload\$name" $bin -Recurse -Force
}
Copy-Item 'Payload\$LOCALAPPDATA\YoloDesktop\*' "$bin\defaults" -Recurse -Force
Copy-Item 'Payload\$APPDATA\YoloDesktop\rtaskmgr' "$bin\defaults" -Recurse -Force
Remove-Item -LiteralPath "$bin\defaults\Drawer\hide.txt" -ErrorAction SilentlyContinue
[IO.File]::WriteAllText("$bin\defaults\Bar\topbar-island.txt","0")
[IO.File]::WriteAllText("$bin\defaults\WinRust\autohide.txt","0")
$conf="$bin\defaults\Stage\settings.json"
$s=(Get-Content $conf -Raw).Replace('"lightFlights": false','"lightFlights": true').Replace('"flightSpeed": 1,','"flightSpeed": 1.2,')
[IO.File]::WriteAllText($conf,$s)
if(!(Get-ChildItem "$bin\part*.on")){New-Item "$bin\part1.on" -ItemType File | Out-Null}
$flags='/nologo','/target:winexe','/platform:x64','/optimize+','/codepage:65001'
& windres.exe -I src src/Launch.rc -O coff -o "$PSScriptRoot\Launch.res.o"
Check-BuildResult
& g++.exe -D_WIN32_WINNT=0x0A00 -std=c++17 -O2 -s -static -municode -mwindows -o "$bin\SilkLaunch.exe" src\Launch.cpp "$PSScriptRoot\Launch.res.o" -lshell32 -lshlwapi -lgdi32 -luser32 -lole32 -lcomctl32 -lshcore -ladvapi32 -lgdiplus
Check-BuildResult
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\BuildDock.ps1"
Check-BuildResult
Copy-Item dock\msvc\release\topbar.exe $bin -Force
Copy-Item README.md dist\使用说明.txt -Force
& $csc @flags "/out:$bin\DesktopControl.exe" /resource:upstream\launcher\public.xml,PublicKey src\Desktop.cs
Check-BuildResult
$files=Get-ChildItem src\Drawer\*.cs -Exclude *Tests.cs | Select-Object -ExpandProperty FullName
& $csc @flags "/out:$bin\DeskFold.exe" $files
Check-BuildResult
& $csc @flags /r:System.Web.Extensions.dll /out:dist\SilkStage.exe /resource:src\Panel.xaml,Panel.xaml "/r:$net\WPF\PresentationFramework.dll" "/r:$net\WPF\PresentationCore.dll" "/r:$net\WPF\WindowsBase.dll" "/r:$net\System.Xaml.dll" src\Panel.cs
Check-BuildResult
$p=Start-Process .\dist\SilkStage.exe -ArgumentList '--test' -Wait -PassThru -WindowStyle Hidden
if($p.ExitCode -ne 0){throw 'Panel smoke test failed'}



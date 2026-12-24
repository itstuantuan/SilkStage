$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$csc="$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
& $csc /nologo /platform:x64 /out:IsolationTest.exe src\IsolationTest.cs
if($LASTEXITCODE){throw 'Isolation test build failed'}
& $csc /nologo /platform:x64 /codepage:65001 /main:ZoomTests /out:ZoomTests.exe src\Drawer\*.cs
if($LASTEXITCODE){throw 'Zoom tests build failed'}
$p=Start-Process .\dist\SilkStage.exe -ArgumentList '--test' -Wait -PassThru -WindowStyle Hidden
if($p.ExitCode){throw 'Panel test failed'}
.\IsolationTest.exe dist\app\StageManagerForWindows.exe Payload\StageManagerForWindows.exe | Tee-Object idle.txt
if($LASTEXITCODE -or (Select-String -Path idle.txt -Pattern 'Zoom failed')){throw 'Test failed. Exit running stage components first.'}

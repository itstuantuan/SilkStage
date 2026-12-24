#requires -Version 7.3
[CmdletBinding()]
param([switch]$CompareInstalled,
 [string]$LocalRoot="$env:LOCALAPPDATA\YoloDesktop",
 [string]$RoamingRoot="$env:APPDATA\YoloDesktop")
$ErrorActionPreference='Stop'
$base=Join-Path $PSScriptRoot 'config'
$listed=@(foreach($line in Get-Content "$PSScriptRoot/defaults.nsh","$PSScriptRoot/setup.nsi"){
 if($line -match '^\s+File "config\\([^"]+)"$'){$Matches[1].Replace('\','/')}
})
$listed=@($listed|Select-Object -Unique)
$actual=@(Get-ChildItem $base -File -Recurse -Force|ForEach-Object {
 if($_.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked settings are not allowed'}
 [IO.Path]::GetRelativePath($base,$_.FullName).Replace('\','/')
})
if(Compare-Object $listed $actual){throw 'Unexpected, missing or duplicated config file. Review the install list.'}
function Read-Setting([string]$Path,[string]$Name,[bool]$Installed){
 if($Name -eq 'WinRust/Tray/panel.ico'){return (Get-FileHash -LiteralPath $Path).Hash}
 $text=[IO.File]::ReadAllText($Path).Replace("`r`n","`n").TrimEnd()
 if(!$Installed -and $text -match '(?im)(?:[a-z]:[\\/]|\\\\|https?://|@|S-1-5-\d+|%userprofile%|^alias\.|^.*(?:password|secret|token|apikey)\s*=)'){throw "Review private data in $Name"}
 switch($Name){
  'WinRust/Island/profile.ini' {
   if(!$Installed -and ($text -notmatch '(?m)^lrclib=0$' -or $text -match '(?m)^lrclib=1$')){throw 'Online lyrics require individual consent'}
   $text=$text.Replace('lrclib=1','lrclib=0')
  }
  'Drawer/preferences.txt' {
   if(!$Installed -and (($text -split "`n") -match '^(?!folder=(?:workspace|opc|Documents\\Codex)$|group\.[^()=/\\]+(?: \(1\))?=[0-3]$)')){throw 'Check folder and group names. Keep personal aliases in preferences.local.txt.'}
  }
  'rtaskmgr/settings.ini' {
   if($Installed){$text=(($text -split "`n") -notmatch '^[xywh]=') -join "`n"}
   if(($text -split "`n") -match '^(?!(?:view|psort|desc|to_tray|tray_asked|theme|etw|gputemp)=\d+$)'){throw 'Review task manager settings'}
  }
  'Stage/settings.json' {
   $json=$text|ConvertFrom-Json -AsHashtable
   if($json.checkUpdates -ne $false){throw 'Keep component auto-update off'}
   # Windows display device names are local to a machine and monitor layout.
   if($json.Contains('displays')){
    if(!$Installed){throw 'Keep display selection local'}
    $json.Remove('displays')
   }
   $text=$json|ConvertTo-Json -Depth 10 -Compress
  }
  'Bar/topbar-pin-order.txt' {if(($text -split "`n") -match '^(?![^()\\/:]+\.lnk$)'){throw 'Review pinned app names'}}
  'Bar/topbar-tray.txt' {if(($text -split "`n") -match '^(?![^()\\/:]+\.exe$)'){throw 'Review tray names'}}
 }
 return $text
}
$diff=@(foreach($name in $listed){
 $expected=Read-Setting (Join-Path $base $name) $name $false
 if(!$CompareInstalled){continue}
 $root=if($name.StartsWith('rtaskmgr/')){$RoamingRoot}else{$LocalRoot}
 $file=Join-Path $root $name
 if(!(Test-Path -LiteralPath $file -PathType Leaf) -or (Read-Setting $file $name $true) -cne $expected){$name}
})
if($diff.Count){throw "Review shared defaults before releasing. Differences in $($diff -join ', ')"}
Write-Host "Checked $($listed.Count) shared defaults. Installed comparison = $CompareInstalled"

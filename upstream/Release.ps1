#requires -Version 7.3
[CmdletBinding()]
param([ValidateSet('Prepare','Verify','Promote')][string]$Action='Verify',
      [string]$OutDir="$PSScriptRoot/dist",[string]$ApproveTag)
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$true
$repo='cyancity/yolo-desktop'
$out=(Resolve-Path -LiteralPath $OutDir).Path
Push-Location $PSScriptRoot
try {
 $v=(Get-Content VERSION -Raw).Trim()
 if($v -notmatch '^\d+\.\d+\.\d+$'){throw 'Expected x.y.z'}
 $tag="v$v"
 & ./Check-Defaults.ps1 -CompareInstalled
 if(git status --porcelain --untracked-files=all){throw 'Commit reviewed sources first'}
 $sha=git rev-parse HEAD
 $source="YOLO-Desktop-$v-source.zip"
 $artifacts=@('YOLO-Desktop.exe','SHA256SUMS.txt','update.txt',$source)
 git archive --format=zip "--output=$out/$source" HEAD
 if($Action -eq 'Prepare'){
  & ./Sign.ps1 -OutDir $out
  $files=$artifacts|ForEach-Object {Join-Path $out $_}
  gh release create $tag @files -R $repo --draft --target main --title "YOLO Desktop $v" --notes "Windows 11 x64 · $sha"
  return
 }
 $release=gh release view $tag -R $repo --json isDraft,assets,tagName |ConvertFrom-Json
 if(!$release.isDraft -or $release.tagName -cne $tag -or $release.assets.Count -ne $artifacts.Count){throw 'Unexpected draft or assets'}
 foreach($file in $artifacts){
  $hash=(Get-FileHash "$out/$file").Hash
  $asset=@($release.assets|Where-Object name -CEQ $file)
  if($asset.Count -ne 1 -or $asset[0].digest -ne "sha256:$hash"){throw "Asset mismatch $file"}
 }
 $local="$env:LOCALAPPDATA\YoloDesktop"
 if(!(Test-Path "$local/preview.on") -or (Get-Content "$local/app/version.txt" -Raw).Trim() -ne $v){throw 'Install this candidate on the preview machine first'}
 if((Get-Content "$out/update.txt" -Raw).Split(' ')[0] -ne $v){throw 'Wrong update version'}
 $argsVerify='--verify "' + $out + '\update.txt" "' + $out + '\YOLO-Desktop.exe"'
 $p=Start-Process "$local/app/DesktopControl.exe" -ArgumentList $argsVerify -WindowStyle Hidden -Wait -PassThru
 if($p.ExitCode){throw 'Installer signature rejected'}
 Write-Host "Verified $tag $sha. Installer and source match the draft."
 if($Action -ne 'Promote'){return}
 if($ApproveTag -cne $tag){throw "Explicit acceptance of $tag required"}
 $latest=gh release view -R $repo --json tagName --jq .tagName
 if([version]$latest.TrimStart('v') -ge [version]$v){throw 'Not newer than latest'}
 if((git remote get-url --push origin) -notin "https://github.com/$repo","https://github.com/$repo.git"){throw 'Unexpected remote'}
 if(git ls-remote origin "refs/tags/$tag"){throw 'Tag already exists'}
 git push origin "$($sha):refs/heads/main"
 gh release edit $tag -R $repo --target $sha --draft=false --latest
}finally{Pop-Location}

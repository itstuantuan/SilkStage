#requires -Version 7.3
[CmdletBinding()]
param(
  [string]$Upstream = 'https://github.com/HuhDept/WinRust.git',
  [string]$Ref = 'main',
  [ValidateSet('All','CoreOnly','PersonalOnly')]
  [string]$Profile = 'CoreOnly',
  [string]$Report = "$PSScriptRoot\dist\upstream-sync.json"
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repo = $PSScriptRoot
$manifestPath = Join-Path $repo 'patches\winrust-main\manifest.json'
$manifest = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
$Report = [IO.Path]::GetFullPath($Report, $repo)
$work = Join-Path $env:TEMP ('YOLO-WinRust-sync-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $work | Out-Null
$reportDir = Split-Path -Parent $Report
if ($reportDir) { New-Item -ItemType Directory -Force -Path $reportDir | Out-Null }
$source = Join-Path $work 'rust'
$rows = [System.Collections.Generic.List[object]]::new()

function Add-Row([string]$Name, [string]$Category, [string]$Status, [string]$Detail) {
  $rows.Add([pscustomobject]@{ patch=$Name; category=$Category; status=$Status; detail=$Detail })
}

try {
  git init -q $source
  Push-Location $source
  git -c core.autocrlf=false fetch --quiet --filter=blob:none --no-tags $Upstream $Ref
  git checkout -q --detach FETCH_HEAD
  $head = (git rev-parse HEAD).Trim()
  $selected = @()
  if ($Profile -in @('All','CoreOnly')) {
    $selected += @($manifest.patches.core_candidates | ForEach-Object { [pscustomobject]@{ name=$_; category='core' } })
  }
  if ($Profile -in @('All','PersonalOnly')) {
    $selected += @($manifest.patches.personal_mods | ForEach-Object { [pscustomobject]@{ name=$_; category='personal' } })
  }
  foreach ($item in $selected) {
    # Every patch is evaluated against a clean upstream tree. The report is a
    # migration map, not an attempt to create the old monolithic patch stack.
    git reset --hard -q HEAD 2>&1 | Out-Null
    $path = Join-Path $repo ('patches\winrust-main\' + $item.name)
    if (!(Test-Path -LiteralPath $path)) {
      Add-Row $item.name $item.category 'missing' 'patch file not found'
      continue
    }
    $knownCommit = $manifest.upstream.patch_commits."$($item.name)"
    if ($knownCommit) {
      $present = git cat-file -e "$knownCommit^{commit}" 2>&1
      $ancestor = $false
      if ($LASTEXITCODE -eq 0) {
        git merge-base --is-ancestor $knownCommit HEAD 2>&1 | Out-Null
        $ancestor = $LASTEXITCODE -eq 0
      }
      if ($ancestor) {
        Add-Row $item.name $item.category 'already-upstream' "upstream commit $knownCommit is an ancestor"
        continue
      }
    }
    $apply = git apply --index --binary --whitespace=nowarn $path 2>&1
    if ($LASTEXITCODE -eq 0) {
      Add-Row $item.name $item.category 'applied' 'patch applies to this upstream ref'
      continue
    }
    $reverse = git apply --reverse --check --binary $path 2>&1
    if ($LASTEXITCODE -eq 0) {
      Add-Row $item.name $item.category 'already-upstream' 'equivalent change is already in this ref'
    } else {
      Add-Row $item.name $item.category 'conflict' (($apply | Out-String).Trim())
      git reset --hard -q HEAD
    }
  }
  $tree = (git write-tree).Trim()
  [pscustomobject]@{
    generated_at = (Get-Date).ToUniversalTime().ToString('o')
    upstream = $Upstream
    ref = $Ref
    commit = $head
    profile = $Profile
    tree = $tree
    patches = @($rows)
  } | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $Report -Encoding utf8
  $rows | Format-Table -AutoSize
  Write-Host "Upstream $head"
  Write-Host "Report $Report"
} finally {
  Pop-Location
  Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}

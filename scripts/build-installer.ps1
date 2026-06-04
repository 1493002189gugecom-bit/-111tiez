param(
  [string]$MakensisPath = "C:\Program Files (x86)\NSIS\Bin\makensis.exe"
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$releaseDir = Join-Path $repoRoot "release"
$nsiPath = Join-Path $repoRoot "installer\tiez-clipboard.nsi"
$appExe = Join-Path $repoRoot "src-tauri\target\release\clipboard-mvp.exe"

if (-not (Test-Path -LiteralPath $appExe)) {
  throw "Release executable not found: $appExe. Run `npm run tauri build` first; the Tauri bundle step may fail, but the release exe must exist."
}

if (-not (Test-Path -LiteralPath $MakensisPath)) {
  throw "makensis.exe not found: $MakensisPath. Install NSIS with `winget install -e --id NSIS.NSIS`."
}

New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null

Push-Location $repoRoot
try {
  & $MakensisPath $nsiPath
  if ($LASTEXITCODE -ne 0) {
    throw "makensis failed with exit code $LASTEXITCODE"
  }
}
finally {
  Pop-Location
}

Get-Item -LiteralPath (Join-Path $releaseDir "Tiez-Clipboard-0.1.0-setup.exe")

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot

Push-Location $repoRoot
try {
  npm run tauri build -- --no-bundle

  & (Join-Path $repoRoot "scripts\build-installer.ps1")
}
finally {
  Pop-Location
}

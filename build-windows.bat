@echo off
chcp 65001 >nul
echo =========================================
echo   Building Werger Translator (Release)
echo =========================================

where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Rust/Cargo not found. Install from https://rustup.rs
  pause
  exit /b 1
)

where npm >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Node.js/npm not found. Install from https://nodejs.org
  pause
  exit /b 1
)

if not exist "node_modules" (
  echo [1/2] Installing @tauri-apps/cli...
  call npm install
  if errorlevel 1 exit /b 1
)

echo [2/2] Compiling optimized Windows binary and installer...
powershell.exe -NoProfile -Command "$keyDir = Join-Path $env:LOCALAPPDATA 'WergerSigning'; if (-not $env:TAURI_SIGNING_PRIVATE_KEY -and (Test-Path (Join-Path $keyDir 'updater.key.protected'))) { $env:TAURI_SIGNING_PRIVATE_KEY = Join-Path $keyDir 'updater.key'; $secure = Get-Content -LiteralPath (Join-Path $keyDir 'updater.key.protected') | ConvertTo-SecureString; $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [System.Net.NetworkCredential]::new('', $secure).Password }; npm.cmd run build; exit $LASTEXITCODE"
if errorlevel 1 exit /b 1

echo.
echo Done! Output files are in:
echo   src-tauri\target\release\werger.exe
echo   src-tauri\target\release\bundle\
pause

@echo off
setlocal
cd /d "%~dp0"
cargo build --release --locked
if errorlevel 1 (
  pause
  exit /b 1
)
start "" "%~dp0target\release\windos.exe"

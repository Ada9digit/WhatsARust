@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Uninstall-WhatsAppFloat.ps1"
if errorlevel 1 (
  echo.
  echo Uninstallation failed. Read the error above.
  pause
  exit /b 1
)
echo.
pause

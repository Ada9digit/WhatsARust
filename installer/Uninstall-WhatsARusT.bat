@echo off
setlocal
set "UNINSTALLER=%TEMP%\WhatsARusT-Uninstall-%RANDOM%.ps1"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$ErrorActionPreference='Stop'; Invoke-WebRequest -Uri 'https://raw.githubusercontent.com/Ada9digit/WhatsARust/feature/browser-companion/installer/Uninstall-WhatsARusT.ps1' -OutFile '%UNINSTALLER%'; & '%UNINSTALLER%'"
set "RESULT=%ERRORLEVEL%"
if exist "%UNINSTALLER%" del "%UNINSTALLER%" >nul 2>&1
if not "%RESULT%"=="0" (
  echo.
  echo Uninstallation did not complete. Review the error above.
  pause
  exit /b %RESULT%
)
echo.
pause

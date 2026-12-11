@echo off
setlocal
set "INSTALLER=%TEMP%\WhatsARusT-Install-%RANDOM%.ps1"
echo Downloading the WhatsARusT installer from GitHub...
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$ErrorActionPreference='Stop'; Invoke-WebRequest -Uri 'https://raw.githubusercontent.com/Ada9digit/WhatsARust/feature/browser-companion/installer/Install-WhatsARusT.ps1' -OutFile '%INSTALLER%'; & '%INSTALLER%'"
set "RESULT=%ERRORLEVEL%"
if exist "%INSTALLER%" del "%INSTALLER%" >nul 2>&1
if not "%RESULT%"=="0" (
  echo.
  echo Installation did not complete. Review the PowerShell error above.
  pause
  exit /b %RESULT%
)
echo.
pause

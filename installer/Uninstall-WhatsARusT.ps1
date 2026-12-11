$ErrorActionPreference = 'Stop'
$hostName = 'com.ada9digit.whatsappfloat'
$keys = @(
  "HKCU:\Software\Google\Chrome\NativeMessagingHosts\$hostName",
  "HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\$hostName"
)
foreach ($key in $keys) {
  if (Test-Path -LiteralPath $key) { Remove-Item -LiteralPath $key -Recurse -Force }
}
$startMenuShortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\WhatsARusT.lnk'
if (Test-Path -LiteralPath $startMenuShortcut) { Remove-Item -LiteralPath $startMenuShortcut -Force }
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\WhatsARusT'
if (Test-Path -LiteralPath $installDir) { Remove-Item -LiteralPath $installDir -Recurse -Force }
Write-Host 'WhatsARusT runner, native helper, and installed files removed.' -ForegroundColor Green
Write-Host 'Remove the WhatsARusT extension separately from brave://extensions or chrome://extensions.'

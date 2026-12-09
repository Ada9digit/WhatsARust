$ErrorActionPreference = "Stop"
$HostName = "com.ada9digit.whatsappfloat"
$keys = @(
    "HKCU:\Software\Google\Chrome\NativeMessagingHosts\$HostName",
    "HKCU:\Software\Microsoft\Edge\NativeMessagingHosts\$HostName",
    "HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\$HostName",
    "HKCU:\Software\Vivaldi\NativeMessagingHosts\$HostName",
    "HKCU:\Software\Chromium\NativeMessagingHosts\$HostName"
)
foreach ($key in $keys) { if (Test-Path $key) { Remove-Item -Path $key -Recurse -Force } }
$installDir = Join-Path $env:LOCALAPPDATA "WhatsAppFloat"
if (Test-Path $installDir) { Remove-Item -Path $installDir -Recurse -Force }
Write-Host "WhatsApp Float native helper has been uninstalled."
Write-Host "Remove the browser extension separately from the browser's extensions page."

$ErrorActionPreference = "Stop"
$HostName = "com.ada9digit.whatsappfloat"
$SourceExe = Join-Path $PSScriptRoot "..\native-host\bin\WhatsAppFloat.Host.exe"
$InstallDir = Join-Path $env:LOCALAPPDATA "WhatsAppFloat"
$HostExe = Join-Path $InstallDir "WhatsAppFloat.Host.exe"
$ManifestPath = Join-Path $InstallDir "native-host.json"

Write-Host "WhatsApp Float native helper installer" -ForegroundColor Cyan
if (-not (Test-Path -LiteralPath $SourceExe -PathType Leaf)) {
    throw "Native helper binary is missing: $SourceExe. Download the Windows native-host artifact from GitHub Actions and place it in native-host\bin."
}
$ExtensionIdsInput = Read-Host "Enter extension ID(s) for installed browsers, separated by commas"
$ExtensionIds = @($ExtensionIdsInput -split '[,;\s]+' | Where-Object { $_ })
if ($ExtensionIds.Count -eq 0 -or @($ExtensionIds | Where-Object { $_ -notmatch '^[a-p]{32}$' }).Count -gt 0) {
    throw "Invalid extension ID. Each ID must contain exactly 32 characters a-p."
}
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -LiteralPath $SourceExe -Destination $HostExe -Force
$manifest = @{
    name = $HostName
    description = "WhatsApp Float Windows Always-on-Top helper"
    path = $HostExe
    type = "stdio"
    allowed_origins = @($ExtensionIds | ForEach-Object { "chrome-extension://$_/" })
}
[System.IO.File]::WriteAllText($ManifestPath, ($manifest | ConvertTo-Json -Depth 4), [System.Text.UTF8Encoding]::new($false))
$registrations = @(
    "HKCU:\Software\Google\Chrome\NativeMessagingHosts\$HostName",
    "HKCU:\Software\Microsoft\Edge\NativeMessagingHosts\$HostName",
    "HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\$HostName",
    "HKCU:\Software\Vivaldi\NativeMessagingHosts\$HostName",
    "HKCU:\Software\Chromium\NativeMessagingHosts\$HostName"
)
foreach ($key in $registrations) {
    New-Item -Path $key -Force | Out-Null
    Set-Item -Path $key -Value $ManifestPath
}
Write-Host "Installed native helper to: $InstallDir" -ForegroundColor Green
Write-Host "No .NET SDK, AutoHotkey, or compiler is required on this laptop."
Write-Host "Close and restart the browser before testing."

$ErrorActionPreference = 'Stop'
$repoZip = 'https://codeload.github.com/Ada9digit/WhatsARust/zip/refs/heads/feature/browser-companion'
$work = Join-Path $env:TEMP ('WhatsARusT-Setup-' + [guid]::NewGuid().ToString('N'))
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\WhatsARusT'
New-Item -ItemType Directory -Force -Path $work, $installDir | Out-Null
try {
    $archive = Join-Path $work 'source.zip'
    Write-Host 'Downloading WhatsARusT from GitHub...' -ForegroundColor Cyan
    Invoke-WebRequest -Uri $repoZip -OutFile $archive
    Expand-Archive -LiteralPath $archive -DestinationPath $work -Force
    $source = Get-ChildItem -LiteralPath $work -Directory | Where-Object { $_.Name -like 'WhatsARust-*' } | Select-Object -First 1
    if (-not $source) { throw 'GitHub source archive could not be extracted.' }
    $extensionDir = Join-Path $installDir 'extension'
    if (Test-Path $extensionDir) { Remove-Item $extensionDir -Recurse -Force }
    Copy-Item -LiteralPath (Join-Path $source.FullName 'extension') -Destination $installDir -Recurse -Force
    $hostSource = Join-Path $source.FullName 'native-host\bin\WhatsAppFloat.Host.exe'
    if (-not (Test-Path -LiteralPath $hostSource)) { throw 'Windows native helper was not found in the GitHub package.' }
    $hostDir = Join-Path $installDir 'native-host'
    New-Item -ItemType Directory -Force -Path $hostDir | Out-Null
    $hostExe = Join-Path $hostDir 'WhatsAppFloat.Host.exe'
    Copy-Item -LiteralPath $hostSource -Destination $hostExe -Force

    Write-Host ''
    Write-Host "Extension folder: $extensionDir" -ForegroundColor Green
    Write-Host "Native helper:    $hostExe" -ForegroundColor Green
    Write-Host ''
    Write-Host '1. In the browser extensions page, enable Developer mode and choose Load unpacked.'
    Write-Host "2. Select this exact folder: $extensionDir"
    Write-Host '3. Copy the 32-character extension ID shown by the browser.'
    $browserCandidates = @(
        (Join-Path $env:ProgramFiles 'BraveSoftware\Brave-Browser\Application\brave.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'BraveSoftware\Brave-Browser\Application\brave.exe'),
        (Join-Path $env:LOCALAPPDATA 'BraveSoftware\Brave-Browser\Application\brave.exe'),
        (Join-Path $env:ProgramFiles 'Google\Chrome\Application\chrome.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Google\Chrome\Application\chrome.exe'),
        (Join-Path $env:LOCALAPPDATA 'Google\Chrome\Application\chrome.exe')
    )
    $browser = $browserCandidates | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    if ($browser) {
        $extensionsUrl = if ((Split-Path $browser -Leaf) -eq 'brave.exe') { 'brave://extensions' } else { 'chrome://extensions' }
        Start-Process -FilePath $browser -ArgumentList @('--new-window', $extensionsUrl)
    }
    $extensionId = Read-Host 'Paste the extension ID here, then press Enter'
    if ($extensionId -notmatch '^[a-p]{32}$') { throw 'Extension ID is invalid. It must contain exactly 32 characters from a to p. Run this installer again after loading the unpacked extension.' }

    $nativeManifest = @{
        name = 'com.ada9digit.whatsappfloat'
        description = 'WhatsARusT Windows Always-on-Top helper'
        path = $hostExe
        type = 'stdio'
        allowed_origins = @("chrome-extension://$extensionId/")
    } | ConvertTo-Json -Depth 4
    $manifestPath = Join-Path $hostDir 'native-host.json'
    [System.IO.File]::WriteAllText($manifestPath, $nativeManifest, [System.Text.UTF8Encoding]::new($false))
    $registryKeys = @(
        'HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.ada9digit.whatsappfloat',
        'HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.ada9digit.whatsappfloat'
    )
    foreach ($key in $registryKeys) {
        New-Item -Path $key -Force | Out-Null
        Set-Item -Path $key -Value $manifestPath
    }
    Write-Host ''
    Write-Host 'WhatsARusT files and Native Messaging helper installed.' -ForegroundColor Green
    Write-Host "Install location: $installDir"
    Write-Host 'Close and restart Brave/Chrome to activate the native helper.'
    Write-Host 'Do not move or delete the extension folder after loading it.'
}
finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
}

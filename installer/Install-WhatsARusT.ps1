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

    $manifestPath = Join-Path $extensionDir 'manifest.json'
    if (-not (Test-Path -LiteralPath $manifestPath)) { throw 'Extension manifest was not found.' }
    $extensionManifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if (-not $extensionManifest.key) { throw 'The extension manifest does not contain its stable public key.' }

    # Chromium derives the unpacked extension ID from the first 16 bytes of
    # SHA-256(public-key DER). The public key is safe to publish in manifest.json.
    $publicKey = [Convert]::FromBase64String([string]$extensionManifest.key)
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    try { $digest = $sha256.ComputeHash($publicKey) }
    finally { $sha256.Dispose() }
    $hex = -join ($digest[0..15] | ForEach-Object { $_.ToString('x2') })
    $hexAlphabet = '0123456789abcdef'
    $idAlphabet = 'abcdefghijklmnop'
    $idChars = foreach ($character in $hex.ToCharArray()) {
        $idAlphabet[$hexAlphabet.IndexOf($character)]
    }
    $extensionId = -join $idChars
    if ($extensionId -notmatch '^[a-p]{32}$') { throw 'Could not derive a valid stable extension ID.' }

    $hostSource = Join-Path $source.FullName 'native-host\bin\WhatsAppFloat.Host.exe'
    if (-not (Test-Path -LiteralPath $hostSource)) {
        throw 'Windows native helper was not found in the GitHub package. Check the latest GitHub Actions package build.'
    }
    $hostDir = Join-Path $installDir 'native-host'
    New-Item -ItemType Directory -Force -Path $hostDir | Out-Null
    $hostExe = Join-Path $hostDir 'WhatsAppFloat.Host.exe'
    Copy-Item -LiteralPath $hostSource -Destination $hostExe -Force

    $nativeManifest = @{
        name = 'com.ada9digit.whatsappfloat'
        description = 'WhatsARusT Windows Always-on-Top helper'
        path = $hostExe
        type = 'stdio'
        allowed_origins = @("chrome-extension://$extensionId/")
    } | ConvertTo-Json -Depth 4
    $nativeManifestPath = Join-Path $hostDir 'native-host.json'
    [System.IO.File]::WriteAllText($nativeManifestPath, $nativeManifest, [System.Text.UTF8Encoding]::new($false))

    # Register both supported Chromium browsers for the current Windows user.
    $registryKeys = @(
        'HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.ada9digit.whatsappfloat',
        'HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.ada9digit.whatsappfloat'
    )
    foreach ($key in $registryKeys) {
        New-Item -Path $key -Force | Out-Null
        Set-Item -Path $key -Value $nativeManifestPath
    }

    $browserCandidates = @(
        (Join-Path $env:ProgramFiles 'BraveSoftware\Brave-Browser\Application\brave.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'BraveSoftware\Brave-Browser\Application\brave.exe'),
        (Join-Path $env:LOCALAPPDATA 'BraveSoftware\Brave-Browser\Application\brave.exe'),
        (Join-Path $env:ProgramFiles 'Google\Chrome\Application\chrome.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Google\Chrome\Application\chrome.exe'),
        (Join-Path $env:LOCALAPPDATA 'Google\Chrome\Application\chrome.exe')
    )
    $browser = $browserCandidates | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1

    Write-Host ''
    Write-Host 'WhatsARusT files and Native Messaging registration installed.' -ForegroundColor Green
    Write-Host "Extension folder: $extensionDir"
    Write-Host "Native helper:    $hostExe"
    Write-Host "Stable extension ID: $extensionId"
    Write-Host ''
    Write-Host 'ONE-TIME BROWSER SETUP:' -ForegroundColor Cyan
    Write-Host '1. Enable Developer mode on the browser extensions page.'
    Write-Host '2. Select Load unpacked and choose the extension folder shown above.'
    Write-Host '3. Do not move or delete the extension folder after loading it.'
    Write-Host ''
    Write-Host 'No extension ID copy/paste is required. The extension starts the native helper through Native Messaging when its service worker starts.'
    Write-Host 'The helper remains active while the browser keeps the Native Messaging connection open and checks WhatsApp windows every 500 ms.'
    Write-Host 'The helper is not intended to be launched manually; the browser starts it with the required standard input/output pipes.'

    if ($browser) {
        $extensionsUrl = if ((Split-Path $browser -Leaf) -eq 'brave.exe') { 'brave://extensions' } else { 'chrome://extensions' }
        Start-Process -FilePath $browser -ArgumentList @('--new-window', $extensionsUrl)
    } else {
        Write-Warning 'Brave or Chrome was not detected. Open the browser extensions page manually after installation.'
    }
}
finally {
    if (Test-Path -LiteralPath $work) {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
}

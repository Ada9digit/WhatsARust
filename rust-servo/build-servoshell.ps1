[CmdletBinding()]
param(
    [string]$ServoRevision = "e202ff6086a60c754818c2c9b7812b41e2e2fe32",
    [switch]$SkipBootstrap
)
$ErrorActionPreference = "Stop"
git config --global core.longpaths true

$ServoRoot = Join-Path $env:TEMP "servo-whatsapp-float"
$Patch = Join-Path $PSScriptRoot "patches\servoshell-frameless.patch"
$Dist = Join-Path $PSScriptRoot "dist"

foreach ($tool in @("git", "rustc", "cargo", "uv")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Required tool '$tool' is missing. Install Rust, Git, and uv before building Servo."
    }
}

if (-not (Test-Path $ServoRoot)) {
    git clone --filter=blob:none --no-checkout https://github.com/servo/servo.git $ServoRoot
    if ($LASTEXITCODE -ne 0) { throw "Could not clone Servo source" }
}
git -C $ServoRoot fetch --depth 1 origin $ServoRevision
if ($LASTEXITCODE -ne 0) { throw "Could not fetch pinned Servo revision" }
git -C $ServoRoot checkout --detach $ServoRevision
if ($LASTEXITCODE -ne 0) { throw "Could not checkout pinned Servo revision" }
git -C $ServoRoot reset --hard $ServoRevision
if ($LASTEXITCODE -ne 0) { throw "Could not reset Servo source tree" }

# GitHub's Windows Server runner does not ship winget. The runner image already
# provides the native build tools, so bypass only Servo's winget package import;
# keep Servo's passive dependency and GStreamer bootstrap enabled.
$PlatformPath = Join-Path $ServoRoot "python\servo\platform\windows.py"
$PlatformSource = [System.IO.File]::ReadAllText($PlatformPath)
$WingetCall = "        _winget_import(force, yes)"
if (($PlatformSource.Split(@($WingetCall), [System.StringSplitOptions]::None).Length - 1) -ne 1) {
    throw "Expected exactly one Servo winget import call; source layout changed."
}
$PlatformSource = $PlatformSource.Replace(
    $WingetCall,
    '        if not os.environ.get("SERVO_SKIP_WINGET"):' + [Environment]::NewLine + '            _winget_import(force, yes)'
)
[System.IO.File]::WriteAllText($PlatformPath, $PlatformSource, [System.Text.UTF8Encoding]::new($false))
$env:SERVO_SKIP_WINGET = "1"

foreach ($tool in @("cmake", "ninja", "clang-cl")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Required native build tool '$tool' is missing from the GitHub Windows runner."
    }
}

# Patch the pinned Servo source with exact, validated substitutions. This avoids
# fragile unified-diff line offsets when upstream changes nearby code.
$GuiPath = Join-Path $ServoRoot "ports\servoshell\desktop\gui.rs"
$HeadedWindowPath = Join-Path $ServoRoot "ports\servoshell\desktop\headed_window.rs"
$GuiSource = [System.IO.File]::ReadAllText($GuiPath)
$ToolbarCondition = "if !headed_window.is_fullscreen_from_document() {"
if (($GuiSource.Split(@($ToolbarCondition), [System.StringSplitOptions]::None).Length - 1) -ne 1) {
    throw "Expected exactly one Servoshell toolbar condition in gui.rs; source layout changed."
}
$GuiSource = $GuiSource.Replace(
    $ToolbarCondition,
    "if false && !headed_window.is_fullscreen_from_document() {"
)
[System.IO.File]::WriteAllText($GuiPath, $GuiSource, [System.Text.UTF8Encoding]::new($false))

$WindowSource = [System.IO.File]::ReadAllText($HeadedWindowPath)
$InitialTitle = 'pub(crate) const INITIAL_WINDOW_TITLE: &str = "Servo";'
if (($WindowSource.Split(@($InitialTitle), [System.StringSplitOptions]::None).Length - 1) -ne 1) {
    throw "Expected exactly one Servoshell initial title in headed_window.rs; source layout changed."
}
$WindowSource = $WindowSource.Replace(
    $InitialTitle,
    'pub(crate) const INITIAL_WINDOW_TITLE: &str = "WhatsApp Float";'
)
[System.IO.File]::WriteAllText($HeadedWindowPath, $WindowSource, [System.Text.UTF8Encoding]::new($false))

if (-not $SkipBootstrap) {
    Push-Location $ServoRoot
    try { .\mach bootstrap; if ($LASTEXITCODE -ne 0) { throw "Servo bootstrap failed with exit code $LASTEXITCODE" } } finally { Pop-Location }
}

Push-Location $ServoRoot
try {
    .\mach build --profile production
    if ($LASTEXITCODE -ne 0) { throw "Servo build failed with exit code $LASTEXITCODE" }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $Dist | Out-Null
$Candidates = @(
    (Join-Path $ServoRoot "target\production\servoshell.exe"),
    (Join-Path $ServoRoot "target\release\servoshell.exe"),
    (Join-Path $ServoRoot "target\production\servo.exe"),
    (Join-Path $ServoRoot "target\release\servo.exe")
)
$Binary = $Candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $Binary) {
    $Binary = Get-ChildItem (Join-Path $ServoRoot "target") -Filter "*.exe" -Recurse |
        Where-Object { $_.Name -in @("servoshell.exe", "servo.exe") } |
        Sort-Object { $_.FullName.Length } |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $Binary) { throw "Servoshell executable was not found under $ServoRoot\target" }
Copy-Item $Binary (Join-Path $Dist "servoshell.exe") -Force
Copy-Item (Join-Path $ServoRoot "LICENSE") (Join-Path $Dist "SERVO-LICENSE") -Force

$BinaryDir = Split-Path -Parent $Binary
$RuntimeDlls = Get-ChildItem $BinaryDir -Filter "*.dll" -File
if (-not $RuntimeDlls) {
    throw "Servo's Windows packaging step did not produce runtime DLLs beside $Binary."
}
Copy-Item $RuntimeDlls.FullName $Dist -Force

$GstRoot = $env:GSTREAMER_1_0_ROOT_MSVC_X86_64
if (-not $GstRoot) { $GstRoot = "C:\gstreamer\1.0\msvc_x86_64" }
$Scanner = Join-Path $GstRoot "libexec\gstreamer-1.0\gst-plugin-scanner.exe"
if (Test-Path $Scanner) { Copy-Item $Scanner (Join-Path $Dist "gst-plugin-scanner.exe") -Force }

foreach ($requiredDll in @("gstreamer-1.0-0.dll", "gstwebrtc-1.0-0.dll")) {
    if (-not (Test-Path (Join-Path $Dist $requiredDll))) {
        throw "Required packaged media runtime DLL is missing: $requiredDll"
    }
}

Write-Host "Servoshell build complete: $(Join-Path $Dist 'servoshell.exe')"
Write-Host "Next: cargo build --release (from $PSScriptRoot)"

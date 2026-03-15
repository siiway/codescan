#Requires -Version 5.1
# codescan installer for Windows
# Usage: iwr https://codescan.siiway.org/install.ps1 | iex
# Or with a specific version: $env:CODESCAN_VERSION="v0.2.0"; iwr ... | iex
[CmdletBinding()]
param()
$ErrorActionPreference = "Stop"

$Repo    = "siiway/codescan"
$BinName = "codescan"

function Write-Info  { param($Msg) Write-Host "  info:  $Msg" -ForegroundColor Cyan }
function Write-Ok    { param($Msg) Write-Host "    ok:  $Msg" -ForegroundColor Green }
function Write-Err   { param($Msg) Write-Host " error:  $Msg" -ForegroundColor Red; exit 1 }

# ── Detect architecture ───────────────────────────────────────────────────────
$Arch = (Get-CimInstance -ClassName Win32_ComputerSystem).SystemType
$Target = switch -Wildcard ($Arch) {
    "*ARM*"  { "aarch64-pc-windows-msvc" }
    default  { "x86_64-pc-windows-msvc"  }
}
Write-Info "Detected target: $Target"

# ── Resolve version ───────────────────────────────────────────────────────────
$Version = $env:CODESCAN_VERSION
if (-not $Version) {
    Write-Info "Fetching latest release tag..."
    try {
        $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -UseBasicParsing
        $Version = $Release.tag_name
    } catch {
        Write-Err "Failed to fetch latest release: $_"
    }
}
if (-not $Version) { Write-Err "Could not determine latest release version" }
Write-Info "Installing codescan $Version"

# ── Determine install directory ───────────────────────────────────────────────
$InstallDir = $env:CODESCAN_INSTALL_DIR
if (-not $InstallDir) {
    # Prefer a user-writable location already on PATH
    $UserBin = Join-Path $env:LOCALAPPDATA "Programs\codescan"
    $InstallDir = $UserBin
}

if (-not (Test-Path $InstallDir)) {
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
}

# ── Download ──────────────────────────────────────────────────────────────────
$Filename = "$BinName-$Version-$Target.zip"
$Url = "https://github.com/$Repo/releases/download/$Version/$Filename"
$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Force -Path $Tmp | Out-Null

Write-Info "Downloading $Url"
$ZipPath = Join-Path $Tmp $Filename
try {
    Invoke-WebRequest -Uri $Url -OutFile $ZipPath -UseBasicParsing
} catch {
    Write-Err "Download failed: $_"
}

# ── Extract ───────────────────────────────────────────────────────────────────
Expand-Archive -Path $ZipPath -DestinationPath $Tmp -Force
Remove-Item $ZipPath

# ── Install ───────────────────────────────────────────────────────────────────
$BinSrc = Join-Path $Tmp "$BinName.exe"
$BinDst = Join-Path $InstallDir "$BinName.exe"
Move-Item -Force $BinSrc $BinDst

# ── Add to PATH (user scope) if not already present ───────────────────────────
$UserPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("PATH", "$UserPath;$InstallDir", "User")
    Write-Info "Added $InstallDir to your PATH (restart your terminal to take effect)"
}

# Clean up
Remove-Item -Recurse -Force $Tmp -ErrorAction SilentlyContinue

Write-Ok "codescan $Version installed to $BinDst"
Write-Host ""
& $BinDst --version

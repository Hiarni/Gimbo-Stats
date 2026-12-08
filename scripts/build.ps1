<#
.SYNOPSIS
  Gimbo Stats build script.

.DESCRIPTION
  Uses the project-local toolchain (.toolchain: Rust 1.99 GNU) if present, otherwise the cargo on
  PATH. Builds the release, optionally runs the tests, and packs dist\GimboStats-<version>\
  (exe, sensor helper, licences, README) into a zip. Icon, version info and manifest are embedded
  by build.rs; no windres is needed. Needs no administrator rights and changes no system settings.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Test
#>
param(
    [switch]$Test,
    [switch]$NoPackage
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# --- toolchain -------------------------------------------------------------------------------
$tc = Join-Path $root '.toolchain'
if (Test-Path (Join-Path $tc 'cargo\bin\cargo.exe')) {
    $env:RUSTUP_HOME = Join-Path $tc 'rustup'
    $env:CARGO_HOME = Join-Path $tc 'cargo'
    $env:PATH = (Join-Path $tc 'cargo\bin') + ';' + $env:PATH
    Write-Host "Toolchain: $tc"
} elseif (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host 'Toolchain: cargo on PATH'
} else {
    Write-Error 'cargo not found. Install Rust as described in README.md > "Build".'
}

# --- build -----------------------------------------------------------------------------------
& cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
if ($Test) {
    & cargo test --release
    if ($LASTEXITCODE -ne 0) { throw "tests failed ($LASTEXITCODE)" }
}

$exe = Join-Path $root 'target\release\GimboStats.exe'
if (-not (Test-Path $exe)) { throw "no output: $exe" }
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Write-Host "Built: $exe ($version, $([math]::Round((Get-Item $exe).Length / 1KB)) KB)"

# --- package ---------------------------------------------------------------------------------
if (-not $NoPackage) {
    $dist = Join-Path $root "dist\GimboStats-$version"
    if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item $exe $dist
    Copy-Item (Join-Path $root 'LICENSE') (Join-Path $dist 'LICENSE.txt')
    Copy-Item (Join-Path $root 'THIRD-PARTY-NOTICES.md') (Join-Path $dist 'THIRD-PARTY-NOTICES.txt')
    Copy-Item (Join-Path $root 'README.md') (Join-Path $dist 'README.md')
    Copy-Item (Join-Path $root 'README.en.md') (Join-Path $dist 'README.en.md')
    Copy-Item -Recurse (Join-Path $root 'licenses') (Join-Path $dist 'licenses')
    Copy-Item (Join-Path $root 'scripts\Install.cmd') (Join-Path $dist 'Install.cmd')
    # optional sensor helper (LibreHardwareMonitorLib): needs the .NET SDK to build
    if (Get-Command dotnet -ErrorAction SilentlyContinue) {
        # built afresh: files of an older build (such as WindowsStats.Sensors.exe before 3.0.0) stay out of the package
        $helperOut = Join-Path $root 'target\sensors\bin\Release'
        if (Test-Path $helperOut) { Remove-Item -Recurse -Force $helperOut }
        # the helper carries the release version, so both executables report the same product version
        & dotnet build (Join-Path $root 'helpers\sensors\GimboStats.Sensors.csproj') -c Release --nologo -v quiet "-p:Version=$version"
        if ($LASTEXITCODE -ne 0) { throw "sensor helper build failed ($LASTEXITCODE)" }
        $helper = Join-Path $root 'target\sensors\bin\Release\net48'
        $sdir = Join-Path $dist 'sensors'
        New-Item -ItemType Directory -Force -Path $sdir | Out-Null
        # -Force: NuGet caches can hand out hidden files, which would otherwise be left out
        Get-ChildItem $helper -Include '*.exe', '*.dll', '*.config' -File -Recurse -Force | Copy-Item -Destination $sdir -Force
        Get-ChildItem $sdir -File -Force | ForEach-Object { $_.Attributes = 'Normal' }
        foreach ($need in 'GimboStats.Sensors.exe', 'LibreHardwareMonitorLib.dll') {
            if (-not (Test-Path (Join-Path $sdir $need))) { throw "sensor helper incomplete: $need missing" }
        }
    } else {
        Write-Warning 'dotnet not found: package built without the sensor helper'
    }
    $zip = Join-Path $root "dist\GimboStats-$version-x64.zip"
    if (Test-Path $zip) { Remove-Item -Force $zip }
    Compress-Archive -Path (Join-Path $dist '*') -DestinationPath $zip
    Write-Host "Package: $zip"
    # the installer, the main download (and what winget installs): the same package inside one
    # exe that installs it for this account (helpers\setup)
    if (Get-Command dotnet -ErrorAction SilentlyContinue) {
        $setupOut = Join-Path $root 'target\setup\bin\Release'
        if (Test-Path $setupOut) { Remove-Item -Recurse -Force $setupOut }
        & dotnet build (Join-Path $root 'helpers\setup\GimboStats.Setup.csproj') -c Release --nologo -v quiet "-p:Version=$version" "-p:Payload=$zip"
        if ($LASTEXITCODE -ne 0) { throw "setup build failed ($LASTEXITCODE)" }
        $setup = Join-Path $root "dist\GimboStats-Setup-$version-x64.exe"
        Copy-Item (Join-Path $setupOut 'net48\GimboStats.Setup.exe') $setup -Force
        Write-Host "Installer: $setup"
    } else {
        Write-Warning 'dotnet not found: no installer built'
    }
    # bridge for Windows Stats 2.x: its in-app update looks for WindowsStats-<v>-x64.zip and swaps
    # in and restarts WindowsStats.exe; that copy of GimboStats.exe hands over to GimboStats.exe
    # (src/migrate.rs). Not for downloading by hand.
    $bridgeDir = Join-Path $root "dist\bridge-$version"
    if (Test-Path $bridgeDir) { Remove-Item -Recurse -Force $bridgeDir }
    Copy-Item -Recurse $dist $bridgeDir
    Copy-Item (Join-Path $bridgeDir 'GimboStats.exe') (Join-Path $bridgeDir 'WindowsStats.exe')
    $bridge = Join-Path $root "dist\WindowsStats-$version-x64.zip"
    if (Test-Path $bridge) { Remove-Item -Force $bridge }
    Compress-Archive -Path (Join-Path $bridgeDir '*') -DestinationPath $bridge
    Remove-Item -Recurse -Force $bridgeDir
    Write-Host "Bridge package (Windows Stats 2.x update): $bridge"
}

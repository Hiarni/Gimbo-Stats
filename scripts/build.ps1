<#
.SYNOPSIS
  Gimbo Stats build script.

.DESCRIPTION
  Builds the release with .toolchain (Rust GNU) or the cargo on PATH, optionally runs the tests,
  and packs dist\GimboStats-<version>\ into a zip and the installer. No administrator rights needed.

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

$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value

# the sensor helper (LibreHardwareMonitorLib, needs the .NET SDK) first: GimboStats.exe carries it
$env:GIMBO_STATS_SENSORS = ''
$dotnet = Get-Command dotnet -ErrorAction SilentlyContinue
if ($dotnet) {
    # built afresh: files of an older build stay out of the package
    $helperOut = Join-Path $root 'target\sensors\bin\Release'
    if (Test-Path $helperOut) { Remove-Item -Recurse -Force $helperOut }
    # the helper carries the release version, so both executables report the same product version
    & dotnet build (Join-Path $root 'helpers\sensors\GimboStats.Sensors.csproj') -c Release --nologo -v quiet "-p:Version=$version"
    if ($LASTEXITCODE -ne 0) { throw "sensor helper build failed ($LASTEXITCODE)" }
    $env:GIMBO_STATS_SENSORS = Join-Path $helperOut 'net48'
} else {
    Write-Warning 'dotnet not found: built without the sensor helper'
}

& cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
if ($Test) {
    & cargo test --release
    if ($LASTEXITCODE -ne 0) { throw "tests failed ($LASTEXITCODE)" }
}

$exe = Join-Path $root 'target\release\GimboStats.exe'
if (-not (Test-Path $exe)) { throw "no output: $exe" }
Write-Host "Built: $exe ($version, $([math]::Round((Get-Item $exe).Length / 1KB)) KB)"

if (-not $NoPackage) {
    $dist = Join-Path $root "dist\GimboStats-$version"
    if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item $exe $dist
    # one EXE and the licence: the helper and the other licence texts are inside it (src\pack.rs)
    Copy-Item (Join-Path $root 'LICENSE') (Join-Path $dist 'LICENSE.txt')
    $zip = Join-Path $root "dist\GimboStats-$version-x64.zip"
    if (Test-Path $zip) { Remove-Item -Force $zip }
    Compress-Archive -Path (Join-Path $dist '*') -DestinationPath $zip
    Write-Host "Package: $zip"
    # the installer: the same package inside one exe (helpers\setup)
    if ($dotnet) {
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
}

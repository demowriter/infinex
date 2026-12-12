[CmdletBinding()]
param(
    [switch] $Test,
    [ValidatePattern('^[A-Za-z0-9_-]+$')][string] $PackageTag
)

$ErrorActionPreference = "Stop"
$native = $PSScriptRoot
$flavor = "Infinex-GPUI-Native"
$release = Join-Path $native "target\release"
if ($PackageTag) { $flavor = "$flavor-$PackageTag" }
$destination = Join-Path $PSScriptRoot "dist\$flavor"
$archive = "$destination.zip"

function Invoke-InfinexCargo {
    param([string[]] $Arguments)
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "cargo $($Arguments -join ' ') failed with code $LASTEXITCODE"
    }
}

# rustup chooses the toolchain from each project's current directory.
Push-Location -LiteralPath $native
try {
    if ($Test) {
        Invoke-InfinexCargo -Arguments @("test", "--release", "--locked")
    }
    Invoke-InfinexCargo -Arguments @("build", "--release", "--locked")
    if ($Test) {
        $nativeExe = Join-Path $release "infinex-gpui.exe"
        $checkLog = Join-Path $native "target\self-check.log"
        $proc = Start-Process -FilePath $nativeExe -ArgumentList "--check-ui" -WindowStyle Hidden -PassThru -RedirectStandardError $checkLog
        if (-not $proc.WaitForExit(60000)) {
            $proc.Kill()
            throw "GPUI render check timed out"
        }
        Get-Content -LiteralPath $checkLog
        if ($proc.ExitCode -ne 0) {
            throw "GPUI render check failed with code $($proc.ExitCode)"
        }
    }
}
finally {
    Pop-Location
}

$null = New-Item -ItemType Directory -Force -Path $destination
$files = @(
    (Join-Path $release "infinex-gpui.exe")
    (Join-Path $PSScriptRoot "README.md")
    (Join-Path $PSScriptRoot "LICENSE")
)
Copy-Item -LiteralPath $files -Destination $destination -Force
Compress-Archive -LiteralPath $files -DestinationPath $archive -Force
Get-Item -LiteralPath $archive | Select-Object FullName, Length

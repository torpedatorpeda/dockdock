$ErrorActionPreference = "Stop"

$RootDir = Resolve-Path (Join-Path $PSScriptRoot "..")
$Version = "0.8.0"
$ReleaseExe = Join-Path $RootDir "target\release\dockdock.exe"
$DistDir = Join-Path $RootDir "dist"
$StageDir = Join-Path $DistDir "dockdock-$Version-win64-portable"
$ZipPath = Join-Path $DistDir "dockdock-$Version-win64-portable.zip"
$IssPath = Join-Path $PSScriptRoot "dockdock.iss"

Push-Location $RootDir
try {
    Write-Host "[1/3] Building dockdock $Version (release, offline)..."
    cargo build --release --offline
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release --offline failed with exit code $LASTEXITCODE"
    }

    if (-not (Test-Path $ReleaseExe)) {
        throw "Release executable not found: $ReleaseExe"
    }

    Write-Host "[2/3] Creating portable archive: $ZipPath"
    New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
    if (Test-Path $StageDir) {
        Remove-Item -Recurse -Force $StageDir
    }
    if (Test-Path $ZipPath) {
        Remove-Item -Force $ZipPath
    }
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null
    Copy-Item -Path $ReleaseExe -Destination (Join-Path $StageDir "dockdock.exe")
    Copy-Item -Path (Join-Path $RootDir "README.md") -Destination (Join-Path $StageDir "README.md")
    Copy-Item -Path (Join-Path $RootDir "README.ru.md") -Destination (Join-Path $StageDir "README.ru.md")
    Copy-Item -Path (Join-Path $RootDir "LICENSE") -Destination (Join-Path $StageDir "LICENSE")
    Compress-Archive -Path (Join-Path $StageDir "*") -DestinationPath $ZipPath -CompressionLevel Optimal
    Remove-Item -Recurse -Force $StageDir

    Write-Host "[3/3] Checking for Inno Setup 6 (ISCC.exe)..."
    $IsccCandidates = @(
        (Get-Command "ISCC.exe" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
    ) | Where-Object { $_ -and (Test-Path $_) }

    $Iscc = $IsccCandidates | Select-Object -First 1
    if ($Iscc) {
        Write-Host "Found ISCC.exe: $Iscc"
        & $Iscc $IssPath
        if ($LASTEXITCODE -ne 0) {
            throw "ISCC.exe failed with exit code $LASTEXITCODE"
        }
        Write-Host "Setup installer created in installer\output\."
    } else {
        Write-Host "ISCC.exe not found; skipped Setup .exe build (portable zip is ready)."
    }

    Write-Host "Done."
} finally {
    Pop-Location
}

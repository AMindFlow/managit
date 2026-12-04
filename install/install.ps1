$ErrorActionPreference = "Stop"

# Enforce TLS 1.2+ on Windows PowerShell 5.1.
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {
}

$Repo = if ($env:MANAGIT_REPO) { $env:MANAGIT_REPO } else { "AMindFlow/managit" }
$Version = if ($env:MANAGIT_VERSION) { $env:MANAGIT_VERSION } else { "latest" }
$InstallDir = if ($env:MANAGIT_INSTALL_DIR) { $env:MANAGIT_INSTALL_DIR } else { Join-Path $HOME ".local\bin" }

$Archive = "managit-x86_64-pc-windows-msvc.zip"
$BaseUrl = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Version"
}

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("managit-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    $ArchivePath = Join-Path $TmpDir $Archive
    $SumsPath = Join-Path $TmpDir "SHA256SUMS"

    Write-Host "Downloading $Archive from $BaseUrl..."
    $iwrParams = @{}
    if ($PSVersionTable.PSVersion.Major -lt 6) {
        $iwrParams["UseBasicParsing"] = $true
    }
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath @iwrParams
    Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS" -OutFile $SumsPath @iwrParams

    $EscapedArchive = [regex]::Escape($Archive)
    $Expected = (Get-Content $SumsPath | ForEach-Object {
        $line = $_.Trim()
        if ($line -match "^([0-9a-fA-F]{64})\s+\*?$EscapedArchive$") {
            $Matches[1]
        }
    }) | Select-Object -First 1
    if (-not $Expected) {
        throw "Checksum entry missing for $Archive in SHA256SUMS"
    }
    $Actual = (Get-FileHash -Algorithm SHA256 -Path $ArchivePath).Hash.ToLowerInvariant()
    if ($Actual -ne $Expected.ToLowerInvariant()) {
        throw "SHA256 verification failed for $Archive"
    }

    Expand-Archive -Path $ArchivePath -DestinationPath $TmpDir -Force
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $ManagitExe = Join-Path $InstallDir "managit.exe"
    Copy-Item -Path (Join-Path $TmpDir "managit.exe") -Destination $ManagitExe -Force

    # Safely install optional `mana.cmd` shim only if no unrelated `mana` command exists in InstallDir.
    $ManaShim = Join-Path $InstallDir "mana.cmd"
    $ManaExe = Join-Path $InstallDir "mana.exe"
    $ShimMarker = ":: managit alias"
    $ShimContent = "@echo off`r`n$ShimMarker`r`n`"%~dp0managit.exe`" %*`r`n"
    if (Test-Path $ManaExe) {
        Write-Host "Installed managit.exe -> $ManagitExe (skipped alias 'mana': $ManaExe already exists)"
    } elseif (-not (Test-Path $ManaShim)) {
        Set-Content -Path $ManaShim -Value $ShimContent -Encoding ASCII
        Write-Host "Installed managit.exe and alias mana.cmd -> $ManagitExe"
    } elseif ((Get-Content $ManaShim -Raw) -like "*$ShimMarker*") {
        Set-Content -Path $ManaShim -Value $ShimContent -Encoding ASCII
        Write-Host "Updated managit.exe and alias mana.cmd -> $ManagitExe"
    } else {
        Write-Host "Installed managit.exe -> $ManagitExe (skipped alias 'mana': $ManaShim already exists)"
    }

    $PathEntries = ($env:PATH -split ";") | ForEach-Object { $_.TrimEnd("\") }
    if ($PathEntries -notcontains $InstallDir.TrimEnd("\")) {
        Write-Host "Add $InstallDir to your PATH to run 'managit' / 'mana' directly."
    }
} finally {
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
}

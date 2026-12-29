# Installs or updates WavePost on Windows. In PowerShell:
#
#   irm https://wavepost.dev/install.ps1 | iex
#
# It fetches the newest release from GitHub, checks our signature on it and starts `wavepost setup`, which shows what it will
# do and asks before it changes anything. $env:WAVEPOST_VERSION = '1.6.0' takes that release instead of the newest one.
& {
    $ErrorActionPreference = 'Stop'
    # The bar makes a download many times slower in Windows PowerShell.
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $from = 'https://github.com/blackshrub/wavepost/releases'
    $signer = 'wavepost namespaces="file" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKPxjNnSE5BHnybFQEHX2aI+1OJ0QC86YC4S/libQ95t'

    $me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    if (-not $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        Write-Host 'A program that starts with Windows needs an administrator. Say yes in the window that opens.'
        $again = "`$env:WAVEPOST_VERSION = '$env:WAVEPOST_VERSION'; irm https://wavepost.dev/install.ps1 | iex"
        Start-Process powershell -Verb RunAs -ArgumentList '-NoExit', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', $again
        return
    }
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'WavePost needs a 64-bit Windows.' }

    $version = $env:WAVEPOST_VERSION
    if (-not $version) {
        $version = (Invoke-RestMethod https://api.github.com/repos/blackshrub/wavepost/releases/latest).tag_name.TrimStart('v')
    }
    $file = "wavepost-$version-windows-amd64.zip"
    $there = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
    New-Item -ItemType Directory $there | Out-Null
    try {
        Write-Host "Fetching WavePost $version"
        foreach ($one in 'SHA256SUMS', 'SHA256SUMS.sig', $file) {
            Invoke-WebRequest -UseBasicParsing "$from/download/v$version/$one" -OutFile (Join-Path $there $one)
        }
        $sums = Join-Path $there 'SHA256SUMS'
        if (Get-Command ssh-keygen -ErrorAction SilentlyContinue) {
            $known = Join-Path $there 'signer'
            [IO.File]::WriteAllText($known, "$signer`n")
            # PowerShell would change the line ends on the way in, and then no signature fits.
            cmd /c "ssh-keygen -Y verify -f `"$known`" -I wavepost -n file -s `"$sums.sig`" < `"$sums`" >nul 2>&1"
            if ($LASTEXITCODE -ne 0) { throw 'The signature on this release is not ours. Nothing was installed.' }
            Write-Host '  ok  signed by us'
        } else {
            Write-Host '  ok  checksum compared, and ssh-keygen is missing for the signature'
        }
        $want = Get-Content $sums | Where-Object { ($_ -split '\s+\*?')[1] -eq $file } | ForEach-Object { ($_ -split '\s+')[0] }
        $got = (Get-FileHash -Algorithm SHA256 (Join-Path $there $file)).Hash
        if (-not $want -or $want -ne $got) { throw 'The download is damaged. Nothing was installed. Try again.' }
        Expand-Archive (Join-Path $there $file) $there
        $program = Get-ChildItem $there -Recurse -Filter wavepost.exe | Select-Object -First 1
        Write-Host ''
        & $program.FullName setup
    } finally {
        Remove-Item -Recurse -Force $there -ErrorAction SilentlyContinue
    }
}

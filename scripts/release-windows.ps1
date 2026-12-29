# Makes the program for Windows that people download: wavepost-VERSION-windows-amd64.zip, and its checksum beside it.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\release-windows.ps1 [-Out FOLDER]
# Runs on Windows, with Rust and the C++ build tools of Visual Studio (with CMake). The dashboard has to lie in web\dist:
# build it in web with pnpm, or copy the folder from the machine that ran scripts/release.sh, which makes the other files.
# The last step takes about 10 GB of memory. The lines of the .sha256 file belong into SHA256SUMS before that is signed.
param([string]$Out)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(.*?)"').Groups[1].Value
if ($version -match '-') { throw "Cargo.toml says $version. Give the release its number first." }
if (-not (Test-Path web\dist\index.html)) { throw 'web\dist holds no dashboard. Build it first, or the program has none.' }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PWD\target" }
if (-not $Out) { $Out = "$target\release-files" }

# With its own C library inside, the program needs no other package on Windows. The assembler NASM is not needed either.
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
$env:AWS_LC_SYS_PREBUILT_NASM = '1'
cargo build --release --locked --quiet --target x86_64-pc-windows-msvc -p wavepost --bin wavepost
if ($LASTEXITCODE) { throw "cargo ended with $LASTEXITCODE" }

$name = "wavepost-$version-windows-amd64"
$folder = "$Out\$name"
if (Test-Path $folder) { Remove-Item -Recurse -Force $folder }
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item "$target\x86_64-pc-windows-msvc\release\wavepost.exe", LICENSE, GPL-3.0.txt, README.md $folder

# It has to start as a stranger would start it, and answer. Only this machine can reach it, and its folder goes away again.
$says = & "$folder\wavepost.exe" --version
if ("$says" -notmatch [regex]::Escape($version)) { throw "The program says it is $says, not $version." }
$env:WAVEPOST_LISTEN = '127.0.0.1:38471'
$env:WAVEPOST_DATA = "$Out\try"
$env:WAVEPOST_UPDATE_CHECK = 'no'
$run = Start-Process "$folder\wavepost.exe" -ArgumentList '--demo' -WindowStyle Hidden -PassThru
try {
  $answer = $null
  for ($i = 0; $i -lt 50 -and -not $answer; $i++) {
    Start-Sleep -Milliseconds 200
    try { $answer = Invoke-WebRequest -UseBasicParsing "http://$env:WAVEPOST_LISTEN/health" -TimeoutSec 2 } catch { }
  }
  if (-not $answer -or $run.HasExited) { throw 'The program does not answer.' }
  "$says answers: $($answer.Content)"
} finally {
  if (-not $run.HasExited) { $run.Kill(); $run.WaitForExit() }
  Remove-Item -Recurse -Force $env:WAVEPOST_DATA -ErrorAction SilentlyContinue
}

# The tar of Windows writes zip files too, with names that every system reads.
$zip = "$Out\$name.zip"
if (Test-Path $zip) { Remove-Item $zip }
& "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C $Out $name
if ($LASTEXITCODE) { throw "tar ended with $LASTEXITCODE" }
$sums = foreach ($file in "$name.zip", "$name/wavepost.exe") { "$((Get-FileHash "$Out\$file").Hash.ToLower())  $file`n" }
[IO.File]::WriteAllText("$Out\$name.sha256", -join $sums)
-join $sums

# Build one Windows release of Nexus. One exe draws the whole shell.
# Usage: packaging\windows\build-release.ps1 [version]
param(
    [string]$Version = "0.4.0"
)
$ErrorActionPreference = "Stop"
$Here = Split-Path -Parent $MyInvocation.MyCommand.Path
$Root = (Resolve-Path (Join-Path $Here "..\..")).Path
Set-Location $Root
$env:NEXUS_RELEASE = $Version

Write-Output "Building nexus-os.exe $Version"
cargo build --release -p os-session --bin nexus-os
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$Exe = Join-Path $Root "target\release\nexus-os.exe"
if (-not (Test-Path $Exe)) { throw "missing $Exe" }

$Stage = Join-Path $Root "dist\Nexus-$Version"
if (Test-Path $Stage) { Remove-Item $Stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $Stage "config") | Out-Null
Copy-Item $Exe (Join-Path $Stage "nexus-os.exe")
Copy-Item (Join-Path $Root "config\system.toml") (Join-Path $Stage "config\system.toml")
$Example = Join-Path $Root "config\xai.key.example"
if (Test-Path $Example) {
    Copy-Item $Example (Join-Path $Stage "config\xai.key.example")
}

@"
Nexus $Version

Run nexus-os.exe. One process draws the island, dock, search, overview, files, privacy, and motion.
Quit with Ctrl+Alt+Shift+Esc. That also puts back anything Nexus changed.

Live answers use your own key. Put one line in %USERPROFILE%\.config\nexus-os\xai.key
or set XAI_API_KEY. Do not put the key in this folder or in git.

READ reads the screen on this PC. FACE looks for a face in frame and does not unlock Windows.
ADV hides the Widgets button and stops OneDrive sync after a second confirm. Files stay.
"@ | Set-Content -Encoding utf8 (Join-Path $Stage "START.txt")

$Zip = Join-Path $Root "dist\Nexus-$Version-windows.zip"
if (Test-Path $Zip) { Remove-Item $Zip -Force }
Compress-Archive -Path $Stage -DestinationPath $Zip
$hash = (Get-FileHash $Zip -Algorithm SHA256).Hash.ToLower()
"$hash  Nexus-$Version-windows.zip" | Set-Content -Encoding ascii "$Zip.sha256"
Write-Output $Zip
Write-Output $hash

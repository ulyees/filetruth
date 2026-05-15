$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$Version = (Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"(.+)"').Matches.Groups[1].Value
$Name = "filetruth-v$Version-windows-x86_64"
$OutDir = Join-Path "dist" $Name
$Zip = Join-Path "dist" "$Name.zip"

cargo build --release

if (Test-Path $OutDir) { Remove-Item $OutDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

Copy-Item "target\release\filetruth.exe" $OutDir
Copy-Item "README.md" $OutDir
Copy-Item "LICENSE-MIT" $OutDir
Copy-Item "LICENSE-APACHE" $OutDir
Copy-Item "filetruth.magic.example" $OutDir

if (Test-Path $Zip) { Remove-Item $Zip -Force }
Compress-Archive -Path "$OutDir\*" -DestinationPath $Zip

Write-Host "Created $Zip"

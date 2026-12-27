# Build Cutacuzcat para Windows 10/11
# Requiere: Rust (https://rustup.rs), WebView2 Runtime (viene en Windows 10/11)
$ErrorActionPreference = "Stop"
Write-Host "Compilando Cutacuzcat Windows..."
cargo build --release
if (!(Test-Path dist)) { New-Item -ItemType Directory -Path dist | Out-Null }
Copy-Item target\release\cutacuscat-windows.exe dist\Cutacuzcat.exe -Force
Write-Host "OK: dist\Cutacuzcat.exe"

# Compilar Cutacuzcat para Windows 10/11 (MSYS2 MinGW64)
# 1) Instala MSYS2: https://www.msys2.org/
# 2) Abre "MSYS2 MINGW64" y ejecuta:
#    pacman -Syu
#    pacman -S --needed mingw-w64-x86_64-toolchain mingw-w64-x86_64-rust mingw-w64-x86_64-gtk3 mingw-w64-x86_64-webkit2gtk3 mingw-w64-x86_64-pkg-config
# 3) Desde la carpeta del proyecto:
#    cargo build --release
# 4) El binario queda en target\release\cutacuzcat.exe
#
# Nota: WebKit2GTK en Windows usa el paquete mingw-w64-x86_64-webkit2gtk3 (GTK3).
# Para distribuir, copia el .exe y las DLLs necesarias (ldd en MSYS2 ayuda).

$ErrorActionPreference = "Stop"
cargo build --release
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item target\release\cutacuzcat.exe dist\cutacuzcat.exe
Write-Host "Binario listo: dist\cutacuzcat.exe"
Write-Host "Empaqueta DLLs de MinGW64 para un ZIP portable."

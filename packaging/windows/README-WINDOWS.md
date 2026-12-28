# Cutacuzcat en Windows 10/11

WebKitGTK/GTK3 en Windows se compila mejor con **MSYS2 (MINGW64)**.

## Requisitos
- Windows 10 o 11 (64-bit)
- MSYS2 https://www.msys2.org/

## Compilar
En la consola **MSYS2 MINGW64**:

```bash
pacman -Syu
pacman -S --needed mingw-w64-x86_64-toolchain mingw-w64-x86_64-rust \
  mingw-w64-x86_64-gtk3 mingw-w64-x86_64-webkit2gtk3 mingw-w64-x86_64-pkg-config \
  mingw-w64-x86_64-gcc

cd /c/ruta/a/navegador_rust
cargo build --release
```

Resultado: `target/release/cutacuzcat.exe`

## ZIP portable
Copiar `cutacuzcat.exe` y las DLLs requeridas desde `C:\msys64\mingw64\bin`.
Puedes ver dependencias con:

```bash
ldd target/release/cutacuzcat.exe | grep /mingw64/bin
```

## Nota
La versión Windows usa GTK3 + WebKit2GTK (webkit2gtk3 de MSYS2). El comportamiento puede variar respecto a Linux.

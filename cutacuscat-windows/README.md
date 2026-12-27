# Cutacuscat Windows (port)

Port separado para Windows 10/11 usando **WebView2 + wry/tao** (Rust).

> Nota: esta es una base/port de Windows. La versión completa con todas las funciones GTK (perfiles, pestañas GTK, notas, gráfico, etc.) está en `../navegador_rust` (Linux/GTK).

## Compilar en Windows 10/11
1. Instalar Rust para Windows (`x86_64-pc-windows-msvc` recomendado): https://rustup.rs/
2. Instalar Microsoft Edge WebView2 Runtime (normalmente ya viene en Windows 10/11).
3. En PowerShell:

```powershell
cd cutacuscat-windows
cargo build --release
```

Resultado: `target\release\cutacuscat-windows.exe`

## Notas
- Usa WebView2 (motor de Edge) en Windows.
- Config local: `%APPDATA%\cutacuscat\config-windows.json`

# Cutacuzcat para Windows 10/11

Port Windows de **Cutacuzcat** (WebView2 + Rust/wry).

Cutacuzcat es un navegador nuevo, independiente y seguro. No es Chrome, Firefox ni Opera.
Diseñado por Agdala (2026, El Salvador).

## Requisitos
- Windows 10 o 11 (64-bit)
- WebView2 Runtime (normalmente ya instalado)
- Rust (para compilar): https://rustup.rs

## Compilar (EXE)
PowerShell:
```powershell
.\build-windows.ps1
```
o CMD:
```bat
build-installer.bat
```

Resultado: `dist\Cutacuzcat.exe`

## Crear instalador (Setup .exe)
1. Compilar el binario (`build-windows.ps1`).
2. Instalar NSIS: https://nsis.sourceforge.io/
3. Ejecutar:
```bat
"C:\Program Files (x86)\NSIS\makensis.exe" installer.nsi
```
Resultado: `dist\Cutacuzcat-Setup-0.1.0.exe`

## Funciones incluidas
- Navegación con barra de URL/búsqueda
- Pestañas (estado)
- Marcadores
- Historial
- Perfiles
- Notas
- Gráfico de cookies/historial (día/sitio)
- Ajustes: inicio, buscador, bloqueador, privacidad
- Modo adaptable escritorio/tablet/smartphone
- Acerca de

## Configuración local
`%APPDATA%\cutacuscat\config-windows.json`

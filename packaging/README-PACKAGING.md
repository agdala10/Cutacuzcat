# Empaquetado de Cutacuscat

## Generado en este entorno
- `dist/cutacuscat_0.1.0_amd64.deb` (Debian/Ubuntu/Linux Mint)
- `dist/cutacuscat-0.1.0-linux-x86_64.tar.gz` (Linux genérico)

## Debian / Ubuntu / Linux Mint (.deb)
```bash
./packaging/linux/build-deb.sh
```
Instalar:
```bash
sudo apt install ./dist/cutacuscat_0.1.0_amd64.deb
```

## Fedora / openSUSE / RHEL (.rpm)
Requiere `rpm-build` y dependencias de desarrollo GTK/WebKit.
```bash
./packaging/linux/build-rpm.sh
```

## Flatpak
Requiere `flatpak-builder` y runtimes de GNOME.
```bash
./packaging/flatpak/build-flatpak.sh
```

## Windows 10/11
Compilar con MSYS2 (MINGW64). Ver `packaging/windows/README-WINDOWS.md`.
No se genera `.exe` en Linux sin toolchain/cross-compile de GTK+WebKit para Windows.

## Notas
- Binario Linux compilado con Rust release (`cargo build --release`).
- Dependencias runtime Linux: GTK3 + WebKit2GTK 4.1.

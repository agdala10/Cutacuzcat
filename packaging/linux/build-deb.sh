#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source ~/.cargo/env 2>/dev/null || true
cargo build --release
VER=0.1.0
ARCH=$(dpkg --print-architecture)
PKGDIR=/tmp/cutacuzcat_${VER}_${ARCH}
rm -rf "$PKGDIR"
mkdir -p "$PKGDIR/DEBIAN" "$PKGDIR/usr/bin" "$PKGDIR/usr/share/applications" "$PKGDIR/usr/share/icons/hicolor/256x256/apps" "$PKGDIR/usr/share/icons/hicolor/128x128/apps" "$PKGDIR/usr/share/icons/hicolor/64x64/apps" "$PKGDIR/usr/share/pixmaps" "$PKGDIR/usr/share/doc/cutacuzcat" "$PKGDIR/usr/share/cutacuzcat/pdfjs"
cp target/release/cutacuzcat "$PKGDIR/usr/bin/"
cp assets/logo.png "$PKGDIR/usr/share/icons/hicolor/256x256/apps/cutacuzcat.png"
cp assets/logo.png "$PKGDIR/usr/share/icons/hicolor/128x128/apps/cutacuzcat.png"
cp assets/logo.png "$PKGDIR/usr/share/icons/hicolor/64x64/apps/cutacuzcat.png"
cp assets/logo.png "$PKGDIR/usr/share/pixmaps/cutacuzcat.png"
cp README.md "$PKGDIR/usr/share/doc/cutacuzcat/" || true
cp packaging/linux/cutacuzcat.desktop "$PKGDIR/usr/share/applications/cutacuzcat.desktop"
cp -r assets/pdfjs/* "$PKGDIR/usr/share/cutacuzcat/pdfjs/"
cat > "$PKGDIR/DEBIAN/control" << CTRL
Package: cutacuzcat
Version: ${VER}
Section: web
Priority: optional
Architecture: ${ARCH}
Maintainer: Agdala <agdala.sv@gmail.com>
Depends: libgtk-3-0, libwebkit2gtk-4.1-0, libc6
Description: Navegador web liviano y seguro (Rust/GTK/WebKitGTK)
 Cutacuzcat es un navegador web liviano diseñado por Agdala (2026).
CTRL
cat > "$PKGDIR/DEBIAN/postinst" << 'POST'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database /usr/share/applications || true; fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then gtk-update-icon-cache -f -t /usr/share/icons/hicolor || true; fi
exit 0
POST
chmod 755 "$PKGDIR/DEBIAN/postinst"
chmod 755 "$PKGDIR/usr/bin/cutacuzcat"
mkdir -p dist
dpkg-deb --build "$PKGDIR" "dist/cutacuzcat_${VER}_${ARCH}.deb"
echo "DEB listo: dist/cutacuzcat_${VER}_${ARCH}.deb"

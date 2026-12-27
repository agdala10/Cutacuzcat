#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source ~/.cargo/env 2>/dev/null || true
cargo build --release
VER=0.1.0
ARCH=$(dpkg --print-architecture)
PKGDIR=/tmp/cutacuscat_${VER}_${ARCH}
rm -rf "$PKGDIR"
mkdir -p "$PKGDIR/DEBIAN" "$PKGDIR/usr/bin" "$PKGDIR/usr/share/applications" "$PKGDIR/usr/share/icons/hicolor/256x256/apps" "$PKGDIR/usr/share/doc/cutacuscat"
cp target/release/cutacuscat "$PKGDIR/usr/bin/"
cp assets/logo.png "$PKGDIR/usr/share/icons/hicolor/256x256/apps/cutacuscat.png"
cp README.md "$PKGDIR/usr/share/doc/cutacuscat/" || true
cp packaging/linux/cutacuscat.desktop "$PKGDIR/usr/share/applications/cutacuscat.desktop"
cat > "$PKGDIR/DEBIAN/control" << CTRL
Package: cutacuscat
Version: ${VER}
Section: web
Priority: optional
Architecture: ${ARCH}
Maintainer: Agdala <agdala.sv@gmail.com>
Depends: libgtk-3-0, libwebkit2gtk-4.1-0, libc6
Description: Navegador web liviano y seguro (Rust/GTK/WebKitGTK)
 Cutacuscat es un navegador web liviano diseñado por Agdala (2026).
CTRL
chmod 755 "$PKGDIR/usr/bin/cutacuscat"
mkdir -p dist
dpkg-deb --build "$PKGDIR" "dist/cutacuscat_${VER}_${ARCH}.deb"
echo "DEB listo: dist/cutacuscat_${VER}_${ARCH}.deb"

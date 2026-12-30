#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source ~/.cargo/env 2>/dev/null || true
cargo build --release
VER=0.1.0
ARCH=$(uname -m)
NAME=cutacuzcat-${VER}-linux-${ARCH}
OUT=/tmp/${NAME}
rm -rf "$OUT"
mkdir -p "$OUT/bin" "$OUT/share/applications" "$OUT/share/icons/hicolor/256x256/apps" "$OUT/share/pixmaps" "$OUT/share/cutacuzcat/pdfjs"
cp target/release/cutacuzcat "$OUT/bin/"
cp packaging/linux/cutacuzcat.desktop "$OUT/share/applications/"
cp assets/logo.png "$OUT/share/icons/hicolor/256x256/apps/cutacuzcat.png"
cp assets/logo.png "$OUT/share/pixmaps/cutacuzcat.png"
cp -r assets/pdfjs/* "$OUT/share/cutacuzcat/pdfjs/"
cat > "$OUT/install.sh" << 'INS'
#!/usr/bin/env bash
set -e
PREFIX=${PREFIX:-/usr/local}
install -Dm755 bin/cutacuzcat "$PREFIX/bin/cutacuzcat"
install -Dm644 share/applications/cutacuzcat.desktop /usr/share/applications/cutacuzcat.desktop
install -Dm644 share/pixmaps/cutacuzcat.png /usr/share/pixmaps/cutacuzcat.png
mkdir -p /usr/share/cutacuzcat/pdfjs
cp -r share/cutacuzcat/pdfjs/* /usr/share/cutacuzcat/pdfjs/
echo "Instalado. Ejecuta: cutacuzcat"
INS
chmod +x "$OUT/install.sh"
mkdir -p dist
tar -C /tmp -czf "dist/${NAME}.tar.gz" "${NAME}"
echo "Tarball listo: dist/${NAME}.tar.gz"

#!/usr/bin/env bash
set -euo pipefail
# Requiere: base-devel rust cargo gtk3 webkit2gtk-4.1
cd "$(dirname "$0")/../.."
VER=0.1.0
NAME=cutacuzcat
TMP=/tmp/${NAME}-${VER}
rm -rf "$TMP"
mkdir -p "$TMP"
cp -r src assets Cargo.toml Cargo.lock README.md packaging "$TMP/" 2>/dev/null || true
tar -C /tmp -czf /tmp/${NAME}-${VER}.tar.gz ${NAME}-${VER}
mkdir -p /tmp/cutacuzcat-arch
cp packaging/arch/PKGBUILD /tmp/cutacuzcat-arch/
cp /tmp/${NAME}-${VER}.tar.gz /tmp/cutacuzcat-arch/
cd /tmp/cutacuzcat-arch
makepkg -f --noconfirm
mkdir -p "$OLDPWD/dist"
cp *.pkg.tar.* "$OLDPWD/dist/"
echo "Paquete Arch listo en dist/"

#!/usr/bin/env bash
set -euo pipefail
# Requiere: flatpak flatpak-builder
# Instalar runtimes:
#   flatpak install flathub org.gnome.Platform//46 org.gnome.Sdk//46 org.freedesktop.Sdk.Extension.rust-stable//23.08
cd "$(dirname "$0")/../.."
mkdir -p dist
flatpak-builder --force-clean --user --install-deps-from=flathub \
  /tmp/cutacuscat-flatpak-build packaging/flatpak/org.agdala.Cutacuscat.yml
flatpak build-export /tmp/cutacuscat-flatpak-repo /tmp/cutacuscat-flatpak-build
flatpak build-bundle /tmp/cutacuscat-flatpak-repo dist/cutacuscat.flatpak org.agdala.Cutacuscat
echo "Flatpak listo: dist/cutacuscat.flatpak"

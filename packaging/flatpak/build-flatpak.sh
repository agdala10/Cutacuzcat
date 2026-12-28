#!/usr/bin/env bash
set -euo pipefail
# Requiere: flatpak flatpak-builder
# Instalar runtimes:
#   flatpak install flathub org.gnome.Platform//46 org.gnome.Sdk//46 org.freedesktop.Sdk.Extension.rust-stable//23.08
cd "$(dirname "$0")/../.."
mkdir -p dist
flatpak-builder --force-clean --user --install-deps-from=flathub \
  /tmp/cutacuzcat-flatpak-build packaging/flatpak/org.agdala.Cutacuzcat.yml
flatpak build-export /tmp/cutacuzcat-flatpak-repo /tmp/cutacuzcat-flatpak-build
flatpak build-bundle /tmp/cutacuzcat-flatpak-repo dist/cutacuzcat.flatpak org.agdala.Cutacuzcat
echo "Flatpak listo: dist/cutacuzcat.flatpak"

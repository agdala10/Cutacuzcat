#!/usr/bin/env bash
set -euo pipefail
# Requiere: rpm-build rust cargo gtk3-devel webkit2gtk4.1-devel
cd "$(dirname "$0")/../.."
VER=0.1.0
NAME=cutacuzcat
mkdir -p ~/rpmbuild/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
T=/tmp/${NAME}-${VER}
rm -rf "$T"
mkdir -p "$T"
cp -r src assets Cargo.toml Cargo.lock README.md packaging "$T/" 2>/dev/null || true
tar -C /tmp -czf ~/rpmbuild/SOURCES/${NAME}-${VER}.tar.gz ${NAME}-${VER}
cp packaging/linux/cutacuzcat.spec ~/rpmbuild/SPECS/
rpmbuild -ba ~/rpmbuild/SPECS/cutacuzcat.spec
echo "RPM listo en ~/rpmbuild/RPMS/"

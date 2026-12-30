# Empaquetado Cutacuzcat

## Linux
- **DEB (Debian/Ubuntu):** `bash packaging/linux/build-deb.sh` → `dist/cutacuzcat_0.1.0_amd64.deb`
- **RPM (Fedora/openSUSE):** `bash packaging/linux/build-rpm.sh` (requiere `rpm-build`)
- **Arch (pacman):** `bash packaging/arch/build-arch.sh` (requiere `base-devel`)
- **Tarball genérico:** `bash packaging/linux/build-tarball.sh` → `dist/cutacuzcat-*-linux-*.tar.gz`
- **Flatpak:** `bash packaging/flatpak/build-flatpak.sh` (requiere flatpak-builder y runtimes GNOME)

## Android
- APK debug:
  ```bash
  cd android
  export ANDROID_HOME=$HOME/Android/Sdk
  export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64
  ./gradlew assembleDebug
  ```
  Salida: `android/app/build/outputs/apk/debug/app-debug.apk`

## Dependencias (Linux build)
- GTK3 + WebKitGTK 4.1 + Rust/Cargo
- Debian/Ubuntu: `libgtk-3-dev libwebkit2gtk-4.1-dev`
- Fedora: `gtk3-devel webkit2gtk4.1-devel`
- Arch: `gtk3 webkit2gtk-4.1`

## Notas
- El navegador usa WebKitGTK (Linux) y WebView (Android), con NovaShield integrado.
- El icono se instala desde `assets/logo.png`.

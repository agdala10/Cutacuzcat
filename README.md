# Cutacuzcat Browser

<p align="center">
  <img src="docs/images/Cutacuscat.png" alt="Cutacuzcat Browser" width="900">
</p>

**Cutacuzcat** es un navegador web nuevo, independiente y diferente. No tiene nada que ver con Chrome, Firefox, Opera ni con navegadores basados en Chromium. Está creado desde cero con una idea clara: ser **liviano, seguro, rápido y fácil de usar**, gastando poca RAM.

Diseñado por **Agdala (2026, El Salvador)**.

---

## ¿Por qué Cutacuzcat es diferente?

- **Independiente:** no usa motor de Chrome ni base Chromium/Firefox/Opera.
- **Ligero:** pensado para consumir poca memoria RAM.
- **Seguro por defecto:** JavaScript en sandbox de WebKit, permisos sensibles denegados, sin ventanas automáticas, sin WebGL/WebAudio/media stream.
- **Privacidad real:** historial y datos locales, modo ventana privada, borrado de cookies/historial, bloqueador de anuncios/rastreadores (opcional).
- **Interfaz clara:** tema azul oscuro elegante, pestañas estilo moderno, menú simple.
- **Funciones útiles propias:** Notas, gráfico visual de historial/cookies, perfiles, marcadores.

---

## Video (Android)

🎬 **Mira Cutacuzcat en acción en Android:**  
[Ver/descargar video demo (Android)](https://github.com/agdala10/Cutacuzcat/releases/download/v0.1.7/cutacuscat-android-demo.mp4)

## Capturas

### Pestañas e interfaz
<p align="center">
  <img src="docs/images/pestañas.png" alt="Pestañas Cutacuzcat" width="900">
</p>

### Notas
Guarda notas e instrucciones relacionadas con cualquier sitio.
<p align="center">
  <img src="docs/images/note.png" alt="Notas Cutacuzcat" width="900">
</p>

### Cookies e historial en gráfico
Visualiza sitios navegados por día/semana/mes en una vista gráfica (estilo mapa de nodos). Haz clic en un sitio para ver las páginas visitadas y doble clic para abrir.
<p align="center">
  <img src="docs/images/cookies graficos.png" alt="Gráfico de cookies e historial" width="900">
</p>

### Acerca de
<p align="center">
  <img src="docs/images/acerca de.png" alt="Acerca de Cutacuzcat" width="500">
</p>

---

## Funciones principales

- **Navegación por pestañas** (nueva pestaña, cerrar, cambiar).
- **Ventana privada** (contexto efímero, sin guardar historial).
- **Perfiles** (Personal/Trabajo/Invitado y personalizados).
- **Marcadores** por perfil.
- **Historial** por perfil.
- **Notas**: guarda notas/instrucciones por sitio o generales.
- **Cookies e historial (gráfico)**: vista visual por día/semana/mes.
- **Bloqueador de anuncios** (apagado por defecto, activable).
- **Buscador configurable**: DuckDuckGo, Google, Bing, Startpage, Wikipedia.
- **Contraseñas y autocompletado** (local por perfil).
- **Modo diseño adaptable**: escritorio/tablet/smartphone.
- **Herramientas de desarrollo**: inspector WebKit.
- **Poca RAM**: cache limitada y diseño liviano.

---

## Seguridad

- Permisos web sensibles denegados (cámara, micrófono, geolocalización, notificaciones, etc.).
- JavaScript aislado por sandbox de WebKit.
- Sin WebGL/WebAudio/media stream.
- Sin acceso automático a archivos locales.
- Solo esquemas seguros (`http`, `https`, `about`, `data`, `blob`, `file`).
- Ventana privada sin persistencia de historial.
- Bloqueador de anuncios/rastreadores opcional.

---

## Descargas

Descarga la última versión desde **[GitHub Releases](https://github.com/agdala10/Cutacuscat/releases/latest)**.

| Plataforma | Archivo | Descarga |
|---|---|---|
| Debian / Ubuntu / Mint | `.deb` | [Descargar .deb](https://github.com/agdala10/Cutacuscat/releases/latest) |
| Linux genérico | `.tar.gz` | [Descargar .tar.gz](https://github.com/agdala10/Cutacuscat/releases/latest) |
| Fedora / openSUSE / RHEL | `.rpm` | [Descargar .rpm](https://github.com/agdala10/Cutacuscat/releases/latest) |
| Flatpak | `.flatpak` | [Descargar Flatpak](https://github.com/agdala10/Cutacuscat/releases/latest) |
| Windows 10/11 | instalador/zip | [Descargar Windows](https://github.com/agdala10/Cutacuscat/releases/latest) |
| Android (8.0+) | `.apk` | [Descargar APK](https://github.com/agdala10/Cutacuscat/releases/latest) |

### Debian / Ubuntu / Linux Mint
```bash
sudo apt install ./cutacuscat_0.1.0_amd64.deb
```

### Linux genérico (.tar.gz)
```bash
tar -xzf cutacuscat-0.1.0-linux-x86_64.tar.gz
cd cutacuscat-0.1.0-linux-x86_64
./install.sh
```

### Flatpak
```bash
flatpak install --user ./cutacuscat.flatpak
flatpak run org.agdala.Cutacuscat
```

### Fedora / openSUSE / RHEL (.rpm)
```bash
sudo rpm -i cutacuscat-0.1.0-1.x86_64.rpm
```

### Windows 10/11
Ver `cutacuscat-windows/README.md` y `packaging/windows/README-WINDOWS.md`.

### Android
Descarga el APK desde [Releases](https://github.com/agdala10/Cutacuscat/releases/latest) e instálalo en tu dispositivo (Android 8.0+).  
Ver `android/README-ANDROID.md` para compilar desde código.

---

## Compilar desde código (Linux)

Dependencias (Debian/Ubuntu/Mint):
```bash
sudo apt install build-essential cargo rustc pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev
```

Compilar:
```bash
cargo build --release
./target/release/cutacuscat
```

---

## Documentación

- [Documentación de usuario](docs/USO.md)
- [Arquitectura técnica](docs/ARQUITECTURA.md)
- [Empaquetado](packaging/README-PACKAGING.md)

---

## Autor

**Agdala** — El Salvador, 2026.  
Comentarios: `agdala.sv@gmail.com`

## Licencia

MIT (ver `LICENSE`).

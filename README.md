# Cutacuzcat Browser + Nova Motor

<p align="center">
  <img src="docs/images/Cutacuscat.png" alt="Cutacuzcat Browser" width="900">
</p>

**Cutacuzcat** es un navegador web nuevo, independiente y diferente. No es Chrome, Firefox, Opera ni Chromium.  
Ahora integra **Nova Motor** (motor propio en desarrollo, creado desde cero) y un sistema de **3 micro-AI** para seguridad/bloqueo inteligente.

Diseñado por **Agdala (2026, El Salvador)**.  
Motor: **Nova Motor** — creado desde cero para optimizar rendimiento, RAM y seguridad. *Powered by Agdala.*

---

## Novedades principales

- **Nova Motor (nuevo):** motor propio en Rust para optimizar carga, render y consumo de memoria.
- **3 Micro-AI (NovaShield):** protección y bloqueo inteligente en tiempo real.
- **Ecualizador de audio/video:** presets (Rock, Metal, HipHop, Pop, Jazz, Clásica, Voz, Manual) + control manual de Graves/Medios/Agudos + extra volumen (>100%).
- **WebGL/Media habilitado (Linux):** mejor soporte para juegos y contenido multimedia.
- **Notas integradas** y **gráfico de cookies/historial**.
- **Android + Linux:** APK firmado y paquetes Linux.

---

## Nova Motor (cómo funciona)

Nova es un motor propio (en evolución) diseñado para ser liviano y seguro:

- **Broker + Renderer** separados por procesos/IPC.
- **Nova Net**: red/control de respuestas.
- **Nova JS / DOM / Render**: pipeline propio para procesamiento y render.
- **NovaShield**: capa de seguridad y bloqueo antes/de la carga de recursos.
- Objetivo: **optimizar todo a un 100%** (rendimiento, RAM y seguridad).

> Nota: en Linux la app principal actual usa WebKitGTK para compatibilidad web completa, con NovaShield integrado. En Android (WebView) también se integra NovaShield/JS inteligente. El motor Nova nativo sigue en desarrollo activo.

---

## 3 Micro-AI (NovaShield)

### 1) Micro-AI AdBlock (anuncios + video ads)
- Bloquea anuncios normales y anuncios de video (incluyendo patrones de YouTube/plataformas de video).
- Funciona de forma **silenciosa** (sin páginas de bloqueo visibles).
- En video usa estrategias de salto/limpieza para evitar esperas largas.

### 2) Micro-AI Seguridad (malware/bloatware/spyware)
- Bloquea dominios/patrones peligrosos (malware, phishing, spyware, trackers, minería, etc.).
- Reduce bloatware y requests basura.

### 3) Micro-AI Threat Intel (aprende y enseña)
- Aprende nuevas reglas/patrones de bloqueo.
- Guarda reglas localmente y las comparte con las otras micro-AI.
- Mejora con el uso (aprendizaje local).

**Indicador visual:** luz verde (lista), roja (trabajando), ámbar (examinando/necesita más tiempo).

---

## Ecualizador (nuevo)

- Presets: **Flat, Rock, Metal, HipHop, Pop, Jazz, Clásica, Voz, Manual**
- Botón para **mostrar/ocultar barras manuales**
- Controles manuales: **Graves / Medios / Agudos**
- **Extra volumen** (>100%, hasta 200%)
- Funciona en audio/video HTML5 (WebAudio)

---

## Funciones principales

- Navegación por pestañas
- Ventana privada
- Perfiles (Personal/Trabajo/Invitado)
- Marcadores e historial por perfil
- **Notas** (guardar ideas/instrucciones por sitio o generales)
- **Gráfico de cookies/historial** (día/semana/mes, estilo mapa de nodos)
- Bloqueador de anuncios (NovaShield)
- Buscador configurable (DuckDuckGo, Google, Bing, Startpage, Wikipedia)
- Modo adaptable (escritorio/tablet/móvil)
- Herramientas de desarrollo (Inspector WebKit en Linux)
- Enfoque en bajo consumo de RAM

---

## Seguridad y privacidad

- Permisos sensibles denegados (cámara, micrófono, geolocalización, etc. según plataforma/configuración)
- JavaScript en sandbox (WebKit)
- Navegación privada
- Borrado de cookies/historial
- NovaShield (3 micro-AI) para bloqueo de ads/trackers/malware

---

## Descargas (Releases)

Descarga desde **[GitHub Releases](https://github.com/agdala10/Cutacuzcat/releases/latest)**.

| Plataforma | Archivo | Estado |
|---|---|---|
| Android (8.0+) | `Cutacuzcat-0.1.10-release.apk` (firmado) | ✅ |
| Debian / Ubuntu / Mint | `cutacuzcat_0.1.0_amd64.deb` | ✅ |
| Linux genérico | `cutacuzcat-0.1.0-linux-x86_64.tar.gz` | ✅ |
| Fedora / openSUSE / RHEL | `.rpm` (script disponible) | Script |
| Flatpak | `.flatpak` (script disponible) | Script |
| Arch Linux | `PKGBUILD` (script disponible) | Script |
| Windows 10/11 | port WebView2 (carpeta/proyecto) | Código |

### Android
Descarga e instala `Cutacuzcat-0.1.10-release.apk`.

### Debian / Ubuntu / Linux Mint
```bash
sudo apt install ./cutacuzcat_0.1.0_amd64.deb
```

### Linux genérico (.tar.gz)
```bash
tar -xzf cutacuzcat-0.1.0-linux-x86_64.tar.gz
cd cutacuzcat-0.1.0-linux-x86_64
./install.sh
```

---

## Compilar desde código

### Linux
Dependencias (Debian/Ubuntu/Mint):
```bash
sudo apt install build-essential cargo rustc pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev
```

Compilar:
```bash
cargo build --release
./target/release/cutacuzcat
```

### Android
Ver `android/README-ANDROID.md`.

---

## Empaquetado

- `packaging/linux/build-deb.sh`
- `packaging/linux/build-rpm.sh`
- `packaging/linux/build-tarball.sh`
- `packaging/arch/build-arch.sh`
- `packaging/flatpak/build-flatpak.sh`

Guía: [packaging/README-PACKAGING.md](packaging/README-PACKAGING.md)

---

## Autor

**Agdala** — El Salvador, 2026 🇸🇻  
Comentarios: `agdala.sv@gmail.com`

## Licencia

MIT (ver `LICENSE`).

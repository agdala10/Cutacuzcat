# Cutacuscat Android

Port Android nativo de **Cutacuscat Browser** (mismas características que la versión de escritorio).

## Características incluidas

- Navegación por pestañas (nueva, cerrar, cambiar).
- Pestaña privada (no guarda historial).
- Perfiles (Personal/Trabajo/Invitado y personalizados).
- Marcadores por perfil.
- Historial por perfil.
- Notas (por sitio o generales).
- Bloqueador de anuncios/rastreadores (opcional, básico por lista de hosts).
- Buscador configurable: DuckDuckGo, Google, Bing, Startpage, Wikipedia.
- Contraseñas y autocompletado (local por perfil, estructura de datos incluida).
- Configuración: página de inicio, JavaScript on/off, bloqueador, autocompletado.
- Borrado de historial/cookies/datos.
- Tema oscuro azul (marca Cutacuscat).
- Interfaz liviana basada en WebView del sistema.

## Seguridad (alineada con la versión de escritorio)

- Solo esquemas seguros (`http`, `https`, `about`, `data`, `blob`).
- JavaScript controlable por configuración.
- Sin ventanas automáticas.
- Sin acceso automático a archivos locales.
- Modo privado sin persistencia de historial.
- Bloqueador de anuncios/rastreadores opcional.

## Requisitos

- Android Studio (recomendado) o SDK de Android + Gradle.
- JDK 17.
- Android SDK Platform 35.
- minSdk 26 (Android 8.0+).

## Compilar

Desde Android Studio:
1. Abrir la carpeta `android/`.
2. Dejar que Gradle sincronice.
3. Ejecutar en un dispositivo/emulador.

Desde terminal (si tienes Gradle instalado):
```bash
cd android
gradle assembleDebug
```

El APK quedará en:
`android/app/build/outputs/apk/debug/app-debug.apk`

## Notas

- Este port usa `WebView` del sistema Android (motor de la plataforma) como la versión Linux usa WebKitGTK.
- Las características y el modelo de datos se mantienen compatibles con la versión de escritorio (perfiles, marcadores, historial, notas, buscador, privacidad).
- Para firma/release, configura un keystore en `app/build.gradle.kts`.

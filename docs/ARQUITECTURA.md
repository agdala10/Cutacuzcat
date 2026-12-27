# Arquitectura técnica — Cutacuzcat

## Resumen
Cutacuzcat es un navegador de escritorio para Linux escrito en Rust.

- UI: GTK3
- Motor web: WebKitGTK
- Persistencia: JSON local (`~/.config/cutacuscat/config.json`)
- Lenguaje: Rust

## Módulos
- `src/main.rs`: arranque, ventana principal, splash, ciclo de vida.
- `src/model.rs`: estado, modelos de datos, persistencia, utilidades.
- `src/webview.rs`: configuración WebKit, pestañas, navegación, descargas, historial.
- `src/content.rs`: scripts de autocompletado y bloqueo de anuncios.
- `src/menu.rs`: menú hamburguesa y atajos.
- `src/dialogs.rs`: diálogos (ajustes, notas, historial, gráfico, perfiles, acerca de).
- `src/theme.rs`: temas CSS y colores.

## Seguridad
- Sandbox de WebKit.
- Permisos web denegados por defecto.
- Esquemas permitidos limitados.
- Ventana privada con contexto efímero.

## Datos locales
La configuración se guarda en:
`~/.config/cutacuscat/config.json`

Incluye perfiles, marcadores, historial, notas, configuración y datos de formulario.

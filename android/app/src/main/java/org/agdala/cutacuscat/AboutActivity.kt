package org.agdala.cutacuscat

import android.os.Bundle
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

class AboutActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Store.applyTheme(Store.load(this).theme)
        title = "Acerca de Cutacuzcat"
        val scroll = ScrollView(this)
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(40, 40, 40, 40)
            setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        }
        scroll.setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        scroll.fitsSystemWindows = true

        val logo = android.widget.ImageView(this).apply {
            setImageResource(R.drawable.logo)
            adjustViewBounds = true
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                600
            )
            scaleType = android.widget.ImageView.ScaleType.FIT_CENTER
        }

        val titleView = TextView(this).apply {
            text = "Cutacuzcat Browser"
            textSize = 26f
            setTextColor(resources.getColor(R.color.cc_accent, theme))
        }
        val version = TextView(this).apply {
            text = "Versión 0.1.0 (Android)\nMotor: Nova Motor (creado desde cero para optimizar todo a un 100%)\nPowered by Agdala · Diseñado por Agdala (2026, El Salvador)"
            textSize = 14f
            setTextColor(resources.getColor(R.color.cc_text_dim, theme))
            setPadding(0, 8, 0, 24)
        }
        val body = TextView(this).apply {
            text = """
Cutacuzcat es un navegador web nuevo, independiente y diferente. Liviano, seguro, rápido y fácil de usar, con poca RAM.

Motor Nova (nuevo, creado desde cero):
• Broker + renderer aislado por procesos/IPC para seguridad y estabilidad.
• Límites de RAM y carga ligera para optimizar rendimiento.
• Módulos de red/JS/render/seguridad (NovaShield) para navegar más rápido y seguro.
• Objetivo: optimizar todo a un 100% (rendimiento, RAM y seguridad).

Características (misma base que la versión de escritorio):
• Navegación por pestañas (nueva pestaña, cerrar, cambiar).
• Pestaña privada (no guarda historial).
• Perfiles (Personal/Trabajo/Invitado y personalizados).
• Marcadores por perfil.
• Historial por perfil.
• Notas (guarda notas/instrucciones por sitio o generales).
• Bloqueador de anuncios/rastreadores (opcional).
• Buscador configurable: DuckDuckGo, Google, Bing, Startpage, Wikipedia.
• Contraseñas y autocompletado (local por perfil).
• Configuración de página de inicio y JavaScript.
• Borrado de cookies/historial.

Seguridad:
• Solo esquemas seguros (http, https, about, data, blob).
• JavaScript controlable.
• Sin ventanas automáticas.
• Sin acceso automático a archivos locales.
• Modo privado sin persistencia de historial.

Port Android nativo (WebView del sistema) manteniendo las mismas características y diseño oscuro azul.

Comentarios: agdala.sv@gmail.com
Licencia: MIT
""".trimIndent()
            textSize = 15f
            setTextColor(resources.getColor(R.color.cc_text, theme))
        }

        layout.addView(logo)
        layout.addView(titleView)
        layout.addView(version)
        layout.addView(body)
        scroll.addView(layout)
        setContentView(scroll)
    }
}

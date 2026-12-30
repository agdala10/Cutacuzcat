package org.agdala.cutacuscat

import android.graphics.Bitmap
import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {

    private lateinit var urlBar: EditText
    private lateinit var imageView: ImageView
    private lateinit var status: TextView
    private lateinit var progress: ProgressBar
    private val history = mutableListOf<String>()
    private var historyIndex = -1
    private val bookmarks = mutableListOf<String>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Store.applyTheme(Store.load(this).theme)
        setContentView(R.layout.activity_main)

        urlBar = findViewById(R.id.urlBar)
        progress = findViewById(R.id.progress)
        val btnGo = findViewById<ImageButton>(R.id.btnGo)
        val btnBack = findViewById<ImageButton>(R.id.btnBack)
        val btnForward = findViewById<ImageButton>(R.id.btnForward)
        val container = findViewById<FrameLayout>(R.id.webContainer)

        status = TextView(this).apply {
            text = "Nova Motor (Android MVP) - listo"
            setTextColor(Color.parseColor("#B7C7DD"))
            textSize = 12f
            setPadding(16, 8, 16, 8)
        }
        imageView = ImageView(this).apply {
            adjustViewBounds = true
            scaleType = ImageView.ScaleType.FIT_CENTER
        }
        val scroll = ScrollView(this)
        val inner = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(status)
            addView(imageView)
        }
        scroll.addView(inner)
        container.removeAllViews()
        container.addView(scroll)

        btnGo.setOnClickListener { navigate(urlBar.text.toString()) }
        btnGo.setOnLongClickListener {
            val u = urlBar.text.toString().trim()
            if (u.isNotEmpty() && !bookmarks.contains(u)) { bookmarks.add(u); Toast.makeText(this, "Marcador guardado (Nova)", Toast.LENGTH_SHORT).show() }
            true
        }
        urlBar.setOnEditorActionListener { _, _, _ -> navigate(urlBar.text.toString()); true }
        btnBack.setOnClickListener {
            if (historyIndex > 0) { historyIndex--; val u = history[historyIndex]; urlBar.setText(u); load(u, push=false) }
        }
        btnForward.setOnClickListener {
            if (historyIndex + 1 < history.size) { historyIndex++; val u = history[historyIndex]; urlBar.setText(u); load(u, push=false) }
        }

        urlBar.setText("https://example.com")
        navigate("https://example.com")
    }

    private fun normalize(input: String): String {
        val t = input.trim()
        if (t.isEmpty()) return "https://example.com"
        if (t.startsWith("http://") || t.startsWith("https://")) return t
        if (t.contains(".") && !t.contains(" ")) return "https://$t"
        return "https://duckduckgo.com/?q=" + t.replace(" ", "+")
    }

    private fun navigate(input: String) {
        val url = normalize(input)
        if (historyIndex < 0 || history.getOrNull(historyIndex) != url) {
            while (history.size - 1 > historyIndex) history.removeAt(history.size - 1)
            history.add(url)
            historyIndex = history.size - 1
        }
        load(url, push=false)
    }

    private fun load(input: String, push: Boolean = false) {
        val url = normalize(input)
        if (push) {
            while (history.size - 1 > historyIndex) history.removeAt(history.size - 1)
            history.add(url); historyIndex = history.size - 1
        }
        status.text = "Cargando con Nova: $url"
        progress.visibility = View.VISIBLE
        thread {
            try {
                val bytes = NovaBridge.renderUrl(url)
                val bmp = ppmToBitmap(bytes)
                val info = try { NovaBridge.lastInfo() } catch (_: Throwable) { "" }
                val lines = info.split("\n")
                val title = lines.getOrNull(0).orEmpty()
                val shield = lines.getOrNull(1).orEmpty()
                runOnUiThread {
                    imageView.setImageBitmap(bmp)
                    status.text = if (title.isNotBlank()) "Nova: $title | $shield" else "Nova OK: $url | $shield"
                    progress.visibility = View.GONE
                }
            } catch (e: Throwable) {
                runOnUiThread {
                    status.text = "Error Nova: ${e.message}"
                    progress.visibility = View.GONE
                }
            }
        }
    }

    private fun ppmToBitmap(bytes: ByteArray): Bitmap {
        val text = String(bytes, Charsets.UTF_8)
        val parts = text.trim().split(Regex("\\s+"))
        if (parts.size < 4 || parts[0] != "P3") {
            return Bitmap.createBitmap(1, 1, Bitmap.Config.ARGB_8888).apply { setPixel(0,0, Color.WHITE) }
        }
        val w = parts[1].toInt()
        val h = parts[2].toInt()
        val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        var i = 4
        val pixels = IntArray(w * h)
        var p = 0
        while (p < pixels.size && i + 2 < parts.size) {
            val r = parts[i++].toInt().coerceIn(0,255)
            val g = parts[i++].toInt().coerceIn(0,255)
            val b = parts[i++].toInt().coerceIn(0,255)
            pixels[p++] = Color.rgb(r, g, b)
        }
        bmp.setPixels(pixels, 0, w, 0, 0, w, h)
        return bmp
    }
}

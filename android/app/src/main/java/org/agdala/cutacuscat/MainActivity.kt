package org.agdala.cutacuscat

import android.annotation.SuppressLint
import android.app.DownloadManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.view.ContextThemeWrapper
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.webkit.CookieManager
import android.webkit.URLUtil
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.PopupMenu
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import java.io.ByteArrayInputStream

class MainActivity : AppCompatActivity() {

    private data class Tab(
        val id: Long = System.nanoTime(),
        val webView: WebView,
        val tabView: View,
        val titleView: TextView,
        var title: String = "Nueva pestaña",
        var url: String = "about:blank",
        val isPrivate: Boolean = false
    )

    private lateinit var state: AppState
    private val tabs = mutableListOf<Tab>()
    private var activeTabId: Long = -1

    private lateinit var tabContainer: LinearLayout
    private lateinit var webContainer: FrameLayout
    private lateinit var urlBar: EditText
    private lateinit var progress: ProgressBar

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        state = Store.load(this)
        setContentView(R.layout.activity_main)

        tabContainer = findViewById(R.id.tabContainer)
        webContainer = findViewById(R.id.webContainer)
        urlBar = findViewById(R.id.urlBar)
        progress = findViewById(R.id.progress)

        findViewById<ImageButton>(R.id.btnNewTab).setOnClickListener { createTab(state.homePage, false) }
        findViewById<ImageButton>(R.id.btnBack).setOnClickListener { currentTab()?.webView?.let { if (it.canGoBack()) it.goBack() } }
        findViewById<ImageButton>(R.id.btnForward).setOnClickListener { currentTab()?.webView?.let { if (it.canGoForward()) it.goForward() } }
        findViewById<ImageButton>(R.id.btnReload).setOnClickListener { currentTab()?.webView?.reload() }
        findViewById<ImageButton>(R.id.btnHome).setOnClickListener { navigateTo(state.homePage) }
        findViewById<ImageButton>(R.id.btnBookmark).setOnClickListener { addBookmarkForCurrent() }
        findViewById<ImageButton>(R.id.btnMenu).setOnClickListener { showMainMenu(it) }

        urlBar.setOnEditorActionListener { _, actionId, event ->
            val go = actionId == EditorInfo.IME_ACTION_GO ||
                (event?.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN)
            if (go) {
                navigateTo(urlBar.text.toString())
                true
            } else false
        }

        handleIntent(intent)
        if (tabs.isEmpty()) createTab(state.homePage, false)
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        if (intent != null) handleIntent(intent)
    }

    private fun handleIntent(intent: Intent) {
        val data = intent.dataString
        if (!data.isNullOrBlank()) {
            createTab(data, false)
        }
    }

    override fun onPause() {
        super.onPause()
        Store.save(this, state)
    }

    override fun onResume() {
        super.onResume()
        val pending = NavBus.pendingUrl
        if (!pending.isNullOrBlank()) {
            NavBus.pendingUrl = null
            val tab = currentTab()
            if (tab != null) navigateTab(tab, pending) else createTab(pending, false)
        }
        // apply settings changes
        val fresh = Store.load(this)
        val jsChanged = fresh.javascriptEnabled != state.javascriptEnabled
        val adChanged = fresh.adBlocker != state.adBlocker
        val homeChanged = fresh.homePage != state.homePage
        val engineChanged = fresh.searchEngine != state.searchEngine
        state = fresh
        urlBar.hint = state.searchEngine.placeholder
        if (jsChanged) {
            tabs.forEach { it.webView.settings.javaScriptEnabled = state.javascriptEnabled; it.webView.reload() }
        }
        if (adChanged) {
            // will apply on next request; reload current
            currentTab()?.webView?.reload()
        }
        if (homeChanged || engineChanged) {
            // no-op, used on next action
        }
    }

    override fun onBackPressed() {
        val tab = currentTab()
        when {
            tab?.webView?.canGoBack() == true -> tab.webView.goBack()
            tabs.size > 1 -> closeTab(tab!!.id)
            else -> super.onBackPressed()
        }
    }

    private fun currentTab(): Tab? = tabs.find { it.id == activeTabId }

    @SuppressLint("SetJavaScriptEnabled")
    private fun createTab(url: String?, isPrivate: Boolean) {
        val webView = WebView(this).apply {
            layoutParams = FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT
            )
            settings.javaScriptEnabled = state.javascriptEnabled
            settings.domStorageEnabled = true
            settings.loadsImagesAutomatically = true
            settings.useWideViewPort = true
            settings.loadWithOverviewMode = true
            settings.builtInZoomControls = true
            settings.displayZoomControls = false
            settings.setSupportMultipleWindows(false)
            settings.javaScriptCanOpenWindowsAutomatically = false
            settings.mediaPlaybackRequiresUserGesture = true
            settings.allowFileAccess = false
            settings.allowContentAccess = false
            if (isPrivate) {
                settings.saveFormData = false
                CookieManager.getInstance().setAcceptCookie(true)
            }
        }

        val tabView = layoutInflater.inflate(android.R.layout.simple_list_item_1, tabContainer, false)
        val titleView = tabView.findViewById<TextView>(android.R.id.text1)
        titleView.text = if (isPrivate) "Privada" else "Nueva pestaña"
        titleView.setTextColor(ContextCompat.getColor(this, R.color.cc_text))
        titleView.textSize = 13f
        titleView.maxLines = 1
        titleView.setPadding(24, 20, 12, 20)
        tabView.background = ContextCompat.getDrawable(this, R.drawable.tab_bg)
        val lp = LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.MATCH_PARENT)
        lp.marginEnd = 8
        tabView.layoutParams = lp
        tabView.minimumWidth = 180

        val tab = Tab(webView = webView, tabView = tabView, titleView = titleView, isPrivate = isPrivate)
        tabs.add(tab)
        tabContainer.addView(tabView)
        webContainer.addView(webView)

        tabView.setOnClickListener { switchToTab(tab.id) }
        tabView.setOnLongClickListener {
            showTabMenu(tab)
            true
        }

        setupWebView(tab)
        switchToTab(tab.id)
        navigateTab(tab, url ?: state.homePage)
    }

    private fun setupWebView(tab: Tab) {
        val webView = tab.webView
        webView.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val uri = request.url
                val scheme = (uri.scheme ?: "").lowercase()
                if (scheme !in listOf("http", "https", "about", "data", "blob")) return true
                val url = uri.toString()
                if (state.adBlocker && UrlUtils.isBlocked(url)) return true
                return false
            }

            override fun onPageStarted(view: WebView, url: String?, favicon: Bitmap?) {
                if (tab.id == activeTabId) {
                    progress.visibility = View.VISIBLE
                    urlBar.setText(url ?: "")
                }
                tab.url = url ?: tab.url
            }

            override fun onPageFinished(view: WebView, url: String?) {
                if (tab.id == activeTabId) progress.visibility = View.GONE
                tab.url = url ?: tab.url
                val title = view.title?.takeIf { it.isNotBlank() } ?: UrlUtils.hostOf(tab.url)
                tab.title = title
                tab.titleView.text = if (tab.isPrivate) "🔒 $title" else title
                if (tab.id == activeTabId) {
                    urlBar.setText(tab.url)
                }
                addHistory(tab)
            }

            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
                val url = request.url.toString()
                if (state.adBlocker && UrlUtils.isBlocked(url)) {
                    return WebResourceResponse("text/plain", "utf-8", ByteArrayInputStream(ByteArray(0)))
                }
                return super.shouldInterceptRequest(view, request)
            }
        }

        webView.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView, newProgress: Int) {
                if (tab.id == activeTabId) {
                    progress.visibility = if (newProgress in 1..99) View.VISIBLE else View.GONE
                    progress.progress = newProgress
                }
            }

            override fun onReceivedTitle(view: WebView, title: String?) {
                val t = title?.takeIf { it.isNotBlank() } ?: "Nueva pestaña"
                tab.title = t
                tab.titleView.text = if (tab.isPrivate) "🔒 $t" else t
            }
        }

        webView.setDownloadListener { url, _, contentDisposition, mimeType, _ ->
            try {
                val request = DownloadManager.Request(Uri.parse(url))
                val filename = URLUtil.guessFileName(url, contentDisposition, mimeType)
                request.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, filename)
                val dm = getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
                dm.enqueue(request)
                Toast.makeText(this, "Descargando: $filename", Toast.LENGTH_SHORT).show()
            } catch (e: Exception) {
                Toast.makeText(this, "No se pudo descargar: ${e.message}", Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun switchToTab(tabId: Long) {
        activeTabId = tabId
        for (tab in tabs) {
            val active = tab.id == tabId
            tab.webView.visibility = if (active) View.VISIBLE else View.GONE
            tab.tabView.background = ContextCompat.getDrawable(
                this,
                if (active) R.drawable.tab_bg_selected else R.drawable.tab_bg
            )
        }
        val tab = currentTab() ?: return
        urlBar.setText(if (tab.url == "about:blank") "" else tab.url)
        progress.visibility = View.GONE
        title = "Cutacuscat - ${tab.title}"
    }

    private fun closeTab(tabId: Long) {
        val idx = tabs.indexOfFirst { it.id == tabId }
        if (idx < 0) return
        val tab = tabs[idx]
        tabContainer.removeView(tab.tabView)
        webContainer.removeView(tab.webView)
        tab.webView.destroy()
        tabs.removeAt(idx)
        if (tabs.isEmpty()) {
            createTab(state.homePage, false)
            return
        }
        if (activeTabId == tabId) {
            val next = tabs.getOrNull(idx.coerceAtMost(tabs.lastIndex)) ?: tabs.last()
            switchToTab(next.id)
        }
    }

    private fun showTabMenu(tab: Tab) {
        val items = arrayOf("Cerrar pestaña", if (tab.isPrivate) "Privada (activa)" else "Abrir pestaña privada")
        AlertDialog.Builder(this)
            .setTitle(tab.title)
            .setItems(items) { _, which ->
                when (which) {
                    0 -> closeTab(tab.id)
                    1 -> if (!tab.isPrivate) createTab(state.homePage, true)
                }
            }
            .show()
    }

    private fun navigateTo(input: String) {
        val tab = currentTab() ?: return
        val target = UrlUtils.normalize(input, state.searchEngine)
        navigateTab(tab, target)
    }

    private fun navigateTab(tab: Tab, url: String) {
        tab.url = url
        tab.webView.loadUrl(url)
        if (tab.id == activeTabId) urlBar.setText(url)
    }

    private fun addHistory(tab: Tab) {
        if (tab.isPrivate) return
        val url = tab.url
        if (url.isBlank() || url == "about:blank") return
        val profile = currentProfileName()
        val last = state.history.lastOrNull()
        if (last != null && last.url == url && last.profile == profile) return
        state.history.add(
            HistoryEntry(
                title = tab.title,
                url = url,
                time = System.currentTimeMillis(),
                profile = profile
            )
        )
        if (state.history.size > 500) {
            state.history = state.history.takeLast(500).toMutableList()
        }
        Store.save(this, state)
    }

    private fun currentProfileName(): String {
        return state.profiles.getOrNull(state.activeProfile)?.name ?: "Personal"
    }

    private fun addBookmarkForCurrent() {
        val tab = currentTab() ?: return
        val profile = state.profiles.getOrNull(state.activeProfile) ?: return
        val nameInput = EditText(this).apply { setText(tab.title) }
        val urlInput = EditText(this).apply { setText(tab.url) }
        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 24, 48, 0)
            addView(TextView(this@MainActivity).apply { text = "Nombre" })
            addView(nameInput)
            addView(TextView(this@MainActivity).apply { text = "URL" })
            addView(urlInput)
        }
        AlertDialog.Builder(this)
            .setTitle("Agregar marcador")
            .setView(container)
            .setPositiveButton("Guardar") { _, _ ->
                val name = nameInput.text.toString().trim().ifEmpty { tab.title }
                val url = urlInput.text.toString().trim().ifEmpty { tab.url }
                profile.bookmarks.add(Bookmark(name, url))
                Store.save(this, state)
                Toast.makeText(this, "Marcador guardado", Toast.LENGTH_SHORT).show()
            }
            .setNegativeButton("Cancelar", null)
            .show()
    }

    private fun showMainMenu(anchor: View) {
        val menu = PopupMenu(ContextThemeWrapper(this, R.style.Theme_Cutacuscat), anchor, Gravity.END)
        menu.menu.add(0, 1, 0, "Nueva pestaña")
        menu.menu.add(0, 2, 1, "Nueva pestaña privada")
        menu.menu.add(0, 3, 2, "Marcadores")
        menu.menu.add(0, 4, 3, "Historial")
        menu.menu.add(0, 5, 4, "Notas")
        menu.menu.add(0, 6, 5, "Agregar marcador")
        menu.menu.add(0, 7, 6, "Configuración")
        menu.menu.add(0, 8, 7, "Acerca de")
        menu.menu.add(0, 9, 8, "Cerrar pestaña")
        menu.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                1 -> createTab(state.homePage, false)
                2 -> createTab(state.homePage, true)
                3 -> startActivity(Intent(this, BookmarksActivity::class.java))
                4 -> startActivity(Intent(this, HistoryActivity::class.java))
                5 -> startActivity(Intent(this, NotesActivity::class.java))
                6 -> addBookmarkForCurrent()
                7 -> startActivity(Intent(this, SettingsActivity::class.java))
                8 -> startActivity(Intent(this, AboutActivity::class.java))
                9 -> currentTab()?.let { closeTab(it.id) }
            }
            true
        }
        menu.show()
    }
}

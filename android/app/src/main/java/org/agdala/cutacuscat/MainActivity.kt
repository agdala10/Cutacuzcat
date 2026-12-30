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
import java.io.ByteArrayInputStream

class MainActivity : AppCompatActivity() {

    private data class Tab(
        val id: Long = System.nanoTime(),
        val webView: WebView,
        var title: String = "Nueva pestaña",
        var url: String = "about:blank",
        val isPrivate: Boolean = false
    )

    private lateinit var state: AppState
    private val tabs = mutableListOf<Tab>()
    private var activeTabId: Long = -1

    private lateinit var webContainer: FrameLayout
    private lateinit var urlBar: EditText
    private lateinit var progress: ProgressBar
    private lateinit var bottomBar: LinearLayout
    private lateinit var downloadIndicator: DownloadCircleView
    private var lastScrollY = 0
    private var barsHidden = false
    private val dlHandler = android.os.Handler(android.os.Looper.getMainLooper())
    private var dlRunnable: Runnable? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        state = Store.load(this)
        Store.applyTheme(state.theme)
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        webContainer = findViewById(R.id.webContainer)
        urlBar = findViewById(R.id.urlBar)
        progress = findViewById(R.id.progress)
        bottomBar = findViewById(R.id.bottomBar)
        downloadIndicator = findViewById(R.id.downloadIndicator)

        findViewById<ImageButton>(R.id.btnBack).setOnClickListener { currentTab()?.webView?.let { if (it.canGoBack()) it.goBack() } }
        findViewById<ImageButton>(R.id.btnForward).setOnClickListener { currentTab()?.webView?.let { if (it.canGoForward()) it.goForward() } }
        findViewById<ImageButton>(R.id.btnReload).setOnClickListener { currentTab()?.webView?.reload() }
        findViewById<ImageButton>(R.id.btnHome).setOnClickListener { navigateTo(state.homePage) }
        findViewById<ImageButton>(R.id.btnGo).setOnClickListener { navigateTo(urlBar.text.toString()) }
        findViewById<ImageButton>(R.id.btnMenu).setOnClickListener { showMainMenu(it) }

        urlBar.setOnEditorActionListener { _, actionId, event ->
            val go = actionId == EditorInfo.IME_ACTION_GO ||
                (event?.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN)
            if (go) {
                navigateTo(urlBar.text.toString())
                true
            } else false
        }
        urlBar.setOnFocusChangeListener { _, hasFocus -> if (hasFocus) showBars() }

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
        val fresh = Store.load(this)
        val jsChanged = fresh.javascriptEnabled != state.javascriptEnabled
        val adChanged = fresh.adBlocker != state.adBlocker
        state = fresh
        urlBar.hint = state.searchEngine.placeholder
        if (jsChanged) {
            tabs.forEach { it.webView.settings.javaScriptEnabled = state.javascriptEnabled; it.webView.reload() }
        }
        if (adChanged) {
            currentTab()?.webView?.reload()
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
            settings.mixedContentMode = android.webkit.WebSettings.MIXED_CONTENT_NEVER_ALLOW
            settings.safeBrowsingEnabled = true
            settings.databaseEnabled = false
            settings.domStorageEnabled = true
            CookieManager.getInstance().setAcceptThirdPartyCookies(this, false)
            if (isPrivate) {
                settings.saveFormData = false
                CookieManager.getInstance().setAcceptCookie(true)
            }
        }

        val tab = Tab(webView = webView, isPrivate = isPrivate)
        tabs.add(tab)
        webContainer.addView(webView)

        setupWebView(tab)
        switchToTab(tab.id)
        navigateTab(tab, url ?: state.homePage)
    }

    private val cosmeticAdBlockJs = """
        (function(){
          if (window.__ccAdBlockApplied) return;
          window.__ccAdBlockApplied = true;
          const css = `
            ins.adsbygoogle, [class*="adsbygoogle"], iframe[src*="doubleclick"], iframe[src*="googlesyndication"],
            iframe[src*="googleadservices"], iframe[src*="taboola"], iframe[src*="outbrain"], iframe[src*="criteo"],
            div[id^="div-gpt-ad"], div[id*="google_ads"], div[class*="ad-banner"], div[class*="adsbox"],
            .ad-container, .ads-container, .advertisement, .ad-slot, .sponsored, [data-ad-slot], [data-adunit],
            ytd-promoted-sparkles-web-renderer, ytd-display-ad-renderer, ytd-ad-slot-renderer,
            ytd-promoted-video-renderer, ytd-in-feed-ad-layout-renderer
            { display: none !important; visibility: hidden !important; height: 0 !important; min-height: 0 !important; overflow: hidden !important; }
          `;
          const style = document.createElement('style');
          style.setAttribute('data-cc','adblock');
          style.textContent = css;
          (document.head || document.documentElement).appendChild(style);
          const clean = function(){
            const sels = [
              "ins.adsbygoogle","iframe[src*='doubleclick']","iframe[src*='googlesyndication']",
              "iframe[src*='taboola']","iframe[src*='outbrain']","div[id^='div-gpt-ad']",
              "[data-ad-slot]","[data-adunit]","ytd-promoted-sparkles-web-renderer",
              "ytd-display-ad-renderer","ytd-ad-slot-renderer","ytd-in-feed-ad-layout-renderer"
            ];
            sels.forEach(s=>{ try{ document.querySelectorAll(s).forEach(el=>el.remove()); }catch(e){} });
          };
          clean();
          setTimeout(clean, 800);
          setTimeout(clean, 2000);
          setTimeout(clean, 5000);
          try {
            const obs = new MutationObserver(()=>clean());
            obs.observe(document.documentElement || document.body, {childList:true, subtree:true});
          } catch(e){}
        })();
    """.trimIndent()

    private fun injectCosmeticAdBlock(tab: Tab) {
        if (!state.adBlocker) return
        tab.webView.evaluateJavascript(cosmeticAdBlockJs, null)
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
                    showBars()
                }
                tab.url = url ?: tab.url
                injectCosmeticAdBlock(tab)
            }

            override fun onPageFinished(view: WebView, url: String?) {
                if (tab.id == activeTabId) progress.visibility = View.GONE
                tab.url = url ?: tab.url
                val title = view.title?.takeIf { it.isNotBlank() } ?: UrlUtils.hostOf(tab.url)
                tab.title = title
                if (tab.id == activeTabId) {
                    urlBar.setText(tab.url)
                    updateTitle()
                }
                injectCosmeticAdBlock(tab)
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
                if (newProgress > 25) injectCosmeticAdBlock(tab)
            }

            override fun onReceivedTitle(view: WebView, title: String?) {
                val t = title?.takeIf { it.isNotBlank() } ?: "Nueva pestaña"
                tab.title = t
                if (tab.id == activeTabId) updateTitle()
            }
        }

        webView.setOnScrollChangeListener { _, _, scrollY, _, oldScrollY ->
            val dy = scrollY - oldScrollY
            if (dy > 10 && !barsHidden && scrollY > 100) {
                hideBars()
            } else if (dy < -10 && barsHidden) {
                showBars()
            }
            lastScrollY = scrollY
        }

        webView.setDownloadListener { url, _, contentDisposition, mimeType, _ ->
            try {
                val request = DownloadManager.Request(Uri.parse(url))
                val filename = URLUtil.guessFileName(url, contentDisposition, mimeType)
                request.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, filename)
                val dm = getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
                val downloadId = dm.enqueue(request)
                Toast.makeText(this, "Descargando: $filename", Toast.LENGTH_SHORT).show()
                trackDownload(downloadId)
            } catch (e: Exception) {
                Toast.makeText(this, "No se pudo descargar: ${e.message}", Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun switchToTab(tabId: Long) {
        activeTabId = tabId
        for (tab in tabs) {
            tab.webView.visibility = if (tab.id == tabId) View.VISIBLE else View.GONE
        }
        val tab = currentTab() ?: return
        urlBar.setText(if (tab.url == "about:blank") "" else tab.url)
        progress.visibility = View.GONE
        showBars()
        updateTitle()
    }

    private fun updateTitle() {
        val tab = currentTab() ?: return
        val prefix = if (tab.isPrivate) "Privada · " else ""
        title = "$prefix${tab.title}"
    }

    private fun closeTab(tabId: Long) {
        val idx = tabs.indexOfFirst { it.id == tabId }
        if (idx < 0) return
        val tab = tabs[idx]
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

    private fun showTabsMenu(anchor: View) {
        val labels = tabs.mapIndexed { i, t ->
            val active = if (t.id == activeTabId) "✓ " else ""
            val priv = if (t.isPrivate) "🔒 " else ""
            "$active$priv${t.title.ifBlank { t.url }}"
        }.toMutableList()
        labels.add("＋ Nueva pestaña")
        labels.add("＋ Nueva pestaña privada")

        AlertDialog.Builder(this)
            .setTitle("Pestañas (${tabs.size})")
            .setItems(labels.toTypedArray()) { _, which ->
                when {
                    which < tabs.size -> {
                        val tab = tabs[which]
                        // tap to switch; offer close via long-press alternative: show action
                        val options = arrayOf("Abrir", "Cerrar")
                        AlertDialog.Builder(this)
                            .setTitle(tab.title)
                            .setItems(options) { _, opt ->
                                when (opt) {
                                    0 -> switchToTab(tab.id)
                                    1 -> closeTab(tab.id)
                                }
                            }.show()
                    }
                    which == tabs.size -> createTab(state.homePage, false)
                    else -> createTab(state.homePage, true)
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

    private fun hideBars() {
        if (barsHidden) return
        barsHidden = true
        bottomBar.animate().translationY(bottomBar.height.toFloat()).setDuration(180).start()
    }

    private fun showBars() {
        if (!barsHidden && bottomBar.translationY == 0f) return
        barsHidden = false
        bottomBar.animate().translationY(0f).setDuration(180).start()
    }

    private fun trackDownload(downloadId: Long) {
        downloadIndicator.active = true
        downloadIndicator.progress = 0
        dlRunnable?.let { dlHandler.removeCallbacks(it) }
        val dm = getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
        val runnable = object : Runnable {
            override fun run() {
                try {
                    val q = DownloadManager.Query().setFilterById(downloadId)
                    val c = dm.query(q)
                    if (c != null && c.moveToFirst()) {
                        val bytesIdx = c.getColumnIndex(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR)
                        val totalIdx = c.getColumnIndex(DownloadManager.COLUMN_TOTAL_SIZE_BYTES)
                        val statusIdx = c.getColumnIndex(DownloadManager.COLUMN_STATUS)
                        val bytes = if (bytesIdx >= 0) c.getLong(bytesIdx) else 0L
                        val total = if (totalIdx >= 0) c.getLong(totalIdx) else -1L
                        val status = if (statusIdx >= 0) c.getInt(statusIdx) else 0
                        c.close()
                        if (total > 0) {
                            downloadIndicator.progress = ((bytes * 100) / total).toInt().coerceIn(0, 100)
                        }
                        when (status) {
                            DownloadManager.STATUS_SUCCESSFUL -> {
                                downloadIndicator.progress = 100
                                dlHandler.postDelayed({ downloadIndicator.active = false }, 1500)
                                return
                            }
                            DownloadManager.STATUS_FAILED -> {
                                downloadIndicator.active = false
                                return
                            }
                        }
                    } else {
                        c?.close()
                    }
                } catch (_: Exception) {}
                dlHandler.postDelayed(this, 500)
            }
        }
        dlRunnable = runnable
        dlHandler.post(runnable)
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
        val wrapper = ContextThemeWrapper(this, R.style.Theme_Cutacuzcat)
        val menu = PopupMenu(wrapper, anchor, Gravity.END)
        menu.menu.add(0, 1, 0, "Nueva pestaña")
        menu.menu.add(0, 2, 1, "Nueva pestaña privada")
        menu.menu.add(0, 10, 2, "Pestañas (${tabs.size})")
        menu.menu.add(0, 3, 3, "Marcadores")
        menu.menu.add(0, 6, 4, "Agregar marcador")
        menu.menu.add(0, 4, 5, "Historial")
        menu.menu.add(0, 11, 6, "Gráfico cookies/historial")
        menu.menu.add(0, 5, 7, "Notas")
        menu.menu.add(0, 7, 8, "Configuración")
        menu.menu.add(0, 8, 9, "Acerca de")
        menu.menu.add(0, 9, 10, "Cerrar pestaña actual")
        menu.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                1 -> createTab(state.homePage, false)
                2 -> createTab(state.homePage, true)
                10 -> showTabsMenu(anchor)
                3 -> startActivity(Intent(this, BookmarksActivity::class.java))
                4 -> startActivity(Intent(this, HistoryActivity::class.java))
                11 -> startActivity(Intent(this, HistoryGraphActivity::class.java))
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

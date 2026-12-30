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
import android.widget.ArrayAdapter
import android.widget.CheckBox
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.PopupMenu
import android.widget.SeekBar
import android.widget.Spinner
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
    private lateinit var aiIndicator: TextView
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
        aiIndicator = findViewById(R.id.aiIndicator)
        setAiState("ready")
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

        webView.addJavascriptInterface(object {
            @android.webkit.JavascriptInterface
            fun learnAd(kind: String, sample: String) {
                try { NovaBridge.learnBlock(kind, sample) } catch (_: Throwable) {}
            }
        }, "NovaAI")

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
                    setAiState("working")
                }
                tab.url = url ?: tab.url
                injectCosmeticAdBlock(tab)
                // inyectar ad-skip temprano (YouTube SPA)
                val adskipEarly = """(function(){ if(window.__ccAdSkip) return; window.__ccAdSkip=true; const learn=(k,s)=>{try{if(window.NovaAI&&NovaAI.learnAd)NovaAI.learnAd(k,s);}catch(e){}}; const clean=()=>{try{document.querySelectorAll('ytd-ad-slot-renderer,ytd-display-ad-renderer,ytd-promoted-sparkles-web-renderer,#player-ads,.ytp-ad-module,.video-ads,ytd-action-companion-ad-renderer').forEach(e=>e.remove());}catch(e){}}; const kill=()=>{try{clean(); const skip=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,button[class*="skip"],.videoAdUiSkipButton,.ytp-ad-overlay-close-button'); if(skip){try{skip.click();skip.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true})); learn('ad','youtube_skip_button');}catch(e){}} const ad=document.querySelector('.ad-showing,.ytp-ad-player-overlay,.ad-interrupting,[class*="ad-interrupting"]'); const v=document.querySelector('video.html5-main-video,video'); if(ad&&v){ learn('video-ad','youtube_ad_showing'); try{v.muted=true; v.playbackRate=16; if(isFinite(v.duration)&&v.duration>0){v.currentTime=Math.max(0,v.duration-0.1);} else {v.currentTime=99999;} }catch(e){} const s2=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button'); if(s2){try{s2.click();}catch(e){}} } if(!ad&&v){ if(v.playbackRate>2) v.playbackRate=1; if(v.muted && !v.dataset.ccUserMuted) v.muted=false; } }catch(e){}}; setInterval(kill,250); try{new MutationObserver(kill).observe(document.documentElement,{childList:true,subtree:true});}catch(e){} })();"""
                view.evaluateJavascript(adskipEarly, null)
            }

            override fun onPageFinished(view: WebView, url: String?) {
                if (tab.id == activeTabId) {
                    progress.visibility = View.GONE
                    setAiState("ready")
                }
                tab.url = url ?: tab.url
                val title = view.title?.takeIf { it.isNotBlank() } ?: UrlUtils.hostOf(tab.url)
                tab.title = title
                if (tab.id == activeTabId) {
                    urlBar.setText(tab.url)
                    updateTitle()
                }
                injectCosmeticAdBlock(tab)
                val eqPrefs = getSharedPreferences("eq", MODE_PRIVATE)
                if (eqPrefs.getBoolean("enabled", false)) applyEqualizerToCurrentTab()
                val adskip = """(function(){ if(window.__ccAdSkip) return; window.__ccAdSkip=true; const learn=(k,s)=>{try{if(window.NovaAI&&NovaAI.learnAd)NovaAI.learnAd(k,s);}catch(e){}}; const clean=()=>{try{document.querySelectorAll('ytd-ad-slot-renderer,ytd-display-ad-renderer,ytd-promoted-sparkles-web-renderer,#player-ads,.ytp-ad-module,.video-ads,ytd-action-companion-ad-renderer').forEach(e=>e.remove());}catch(e){}}; const kill=()=>{try{clean(); const skip=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,button[class*="skip"],.videoAdUiSkipButton,.ytp-ad-overlay-close-button'); if(skip){try{skip.click();skip.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true})); learn('ad','youtube_skip_button');}catch(e){}} const ad=document.querySelector('.ad-showing,.ytp-ad-player-overlay,.ad-interrupting,[class*="ad-interrupting"]'); const v=document.querySelector('video.html5-main-video,video'); if(ad&&v){ learn('video-ad','youtube.com/get_midroll_'); learn('video-ad','youtube_ad_showing'); try{v.muted=true; v.playbackRate=16; if(isFinite(v.duration)&&v.duration>0){v.currentTime=Math.max(0,v.duration-0.1);} else {v.currentTime=99999;} }catch(e){} const s2=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button'); if(s2){try{s2.click();}catch(e){}} } if(!ad&&v){ if(v.playbackRate>2) v.playbackRate=1; if(v.muted && !v.dataset.ccUserMuted) v.muted=false; } }catch(e){}}; setInterval(kill,250); try{new MutationObserver(kill).observe(document.documentElement,{childList:true,subtree:true});}catch(e){} })();"""
                view.evaluateJavascript(adskip, null)
                addHistory(tab)
            }

            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
                val url = request.url.toString()
                val lower = url.lowercase()
                // No bloquear reproducción de video legítima
                val isMediaStream = (lower.contains("googlevideo.com/videoplayback") && !lower.contains("adformat=") && !lower.contains("&ctier=") && !lower.contains("&oad="))
                // YouTube: no bloquear a nivel red (causa pantalla negra/timeout 36s). El JS salta el anuncio al instante.
                val isYouTube = lower.contains("youtube.com") || lower.contains("googlevideo.com") || lower.contains("ytimg.com") || lower.contains("ggpht.com")
                val blocked = !isMediaStream && !isYouTube && ((state.adBlocker && UrlUtils.isBlocked(url)) || (try { NovaBridge.shouldBlock(url) } catch (_: Throwable) { false }))
                if (blocked) {
                    // bloqueo sigiloso (sin cambiar luces por cada request)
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
                    when {
                        newProgress in 1..30 -> setAiState("checking")
                        newProgress in 31..99 -> setAiState("working")
                        newProgress >= 100 -> setAiState("ready")
                    }
                }
                if (newProgress > 10) {
                    injectCosmeticAdBlock(tab)
                    val adskipProg = """(function(){ if(window.__ccAdSkip) return; window.__ccAdSkip=true; const learn=(k,s)=>{try{if(window.NovaAI&&NovaAI.learnAd)NovaAI.learnAd(k,s);}catch(e){}}; const clean=()=>{try{document.querySelectorAll('ytd-ad-slot-renderer,ytd-display-ad-renderer,ytd-promoted-sparkles-web-renderer,#player-ads,.ytp-ad-module,.video-ads,ytd-action-companion-ad-renderer').forEach(e=>e.remove());}catch(e){}}; const kill=()=>{try{clean(); const skip=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,button[class*="skip"],.videoAdUiSkipButton,.ytp-ad-overlay-close-button'); if(skip){try{skip.click();skip.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true})); learn('ad','youtube_skip_button');}catch(e){}} const ad=document.querySelector('.ad-showing,.ytp-ad-player-overlay,.ad-interrupting,[class*="ad-interrupting"]'); const v=document.querySelector('video.html5-main-video,video'); if(ad&&v){ learn('video-ad','youtube_ad_showing'); try{v.muted=true; v.playbackRate=16; if(isFinite(v.duration)&&v.duration>0){v.currentTime=Math.max(0,v.duration-0.1);} else {v.currentTime=99999;} }catch(e){} const s2=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button'); if(s2){try{s2.click();}catch(e){}} } if(!ad&&v){ if(v.playbackRate>2) v.playbackRate=1; if(v.muted && !v.dataset.ccUserMuted) v.muted=false; } }catch(e){}}; setInterval(kill,250); try{new MutationObserver(kill).observe(document.documentElement,{childList:true,subtree:true});}catch(e){} })();"""
                    view.evaluateJavascript(adskipProg, null)
                }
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
        menu.menu.add(0, 12, 9, "Ecualizador / Volumen")
        menu.menu.add(0, 8, 10, "Acerca de")
        menu.menu.add(0, 9, 11, "Cerrar pestaña actual")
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
                12 -> showEqualizerDialog()
                8 -> startActivity(Intent(this, AboutActivity::class.java))
                9 -> currentTab()?.let { closeTab(it.id) }
            }
            true
        }
        menu.show()
    }

    private fun setAiState(state: String) {
        when (state) {
            "working" -> { aiIndicator.setTextColor(android.graphics.Color.parseColor("#FF5D6C")); aiIndicator.text = "●" ; aiIndicator.contentDescription = "Micro-IA: trabajando" }
            "checking" -> { aiIndicator.setTextColor(android.graphics.Color.parseColor("#F5C84C")); aiIndicator.text = "●" ; aiIndicator.contentDescription = "Micro-IA: examinando" }
            else -> { aiIndicator.setTextColor(android.graphics.Color.parseColor("#39D98A")); aiIndicator.text = "●" ; aiIndicator.contentDescription = "Micro-IA: lista" }
        }
    }

    private fun showEqualizerDialog() {
        val prefs = getSharedPreferences("eq", MODE_PRIVATE)
        val enabled = prefs.getBoolean("enabled", false)
        val extra = prefs.getBoolean("extra", false)
        val gain = prefs.getFloat("gain", 1.0f)
        val preset = prefs.getString("preset", "Flat") ?: "Flat"
        val bass = prefs.getFloat("bass", 0f)
        val mid = prefs.getFloat("mid", 0f)
        val treble = prefs.getFloat("treble", 0f)
        val presets = arrayOf("Flat","Rock","Metal","Hiphop","Pop","Jazz","Clasica","Voz","Manual")

        val layout = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(40,24,40,8) }
        val cbEnable = CheckBox(this).apply { text = "Activar ecualizador"; isChecked = enabled }
        val cbExtra = CheckBox(this).apply { text = "Extra volumen (>100%)"; isChecked = extra }
        val spinner = Spinner(this)
        val adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, presets)
        spinner.adapter = adapter
        spinner.setSelection(presets.indexOf(preset).coerceAtLeast(0))
        val gainLabel = TextView(this).apply { text = "Volumen: ${(gain*100).toInt()}% (1.0=100%, 2.0=200%)" }
        val seek = SeekBar(this).apply { max = 150; progress = ((gain - 0.5f) * 100).toInt().coerceIn(0,150) }
        seek.setOnSeekBarChangeListener(object: SeekBar.OnSeekBarChangeListener{
            override fun onProgressChanged(seekBar: SeekBar?, progress: Int, fromUser: Boolean) {
                val g = 0.5f + (progress/100f)
                gainLabel.text = "Volumen: ${(g*100).toInt()}% (1.0=100%, 2.0=200%)"
            }
            override fun onStartTrackingTouch(seekBar: SeekBar?) {}
            override fun onStopTrackingTouch(seekBar: SeekBar?) {}
        })

        // Barras manuales
        val barsBox = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; visibility = if (preset=="Manual") android.view.View.VISIBLE else android.view.View.GONE }
        fun mkBand(label:String, value:Float): Pair<SeekBar, TextView> {
            val tv = TextView(this).apply { text = "$label: ${value.toInt()} dB" }
            val sb = SeekBar(this).apply { max = 20; progress = (value + 10).toInt().coerceIn(0,20) }
            sb.setOnSeekBarChangeListener(object: SeekBar.OnSeekBarChangeListener{
                override fun onProgressChanged(seekBar: SeekBar?, progress: Int, fromUser: Boolean) { tv.text = "$label: ${progress-10} dB" }
                override fun onStartTrackingTouch(seekBar: SeekBar?) {}
                override fun onStopTrackingTouch(seekBar: SeekBar?) {}
            })
            barsBox.addView(tv); barsBox.addView(sb)
            return Pair(sb,tv)
        }
        val (bassSeek, _) = mkBand("Graves (Bass)", bass)
        val (midSeek, _) = mkBand("Medios (Mid)", mid)
        val (trebleSeek, _) = mkBand("Agudos (Treble)", treble)

        val toggleBars = android.widget.Button(this).apply { text = "Mostrar/Ocultar barras manuales" }
        toggleBars.setOnClickListener {
            val show = barsBox.visibility != android.view.View.VISIBLE
            barsBox.visibility = if (show) android.view.View.VISIBLE else android.view.View.GONE
            if (show) spinner.setSelection(presets.indexOf("Manual"))
        }

        layout.addView(cbEnable)
        layout.addView(TextView(this).apply { text = "Preset:" })
        layout.addView(spinner)
        layout.addView(toggleBars)
        layout.addView(barsBox)
        layout.addView(cbExtra)
        layout.addView(gainLabel)
        layout.addView(seek)

        android.app.AlertDialog.Builder(this)
            .setTitle("Ecualizador / Volumen")
            .setView(layout)
            .setNegativeButton("Cerrar", null)
            .setPositiveButton("Aplicar") { _, _ ->
                val g = 0.5f + (seek.progress/100f)
                val p = spinner.selectedItem?.toString() ?: "Flat"
                prefs.edit().putBoolean("enabled", cbEnable.isChecked)
                    .putBoolean("extra", cbExtra.isChecked)
                    .putFloat("gain", g)
                    .putString("preset", p)
                    .putFloat("bass", (bassSeek.progress - 10).toFloat())
                    .putFloat("mid", (midSeek.progress - 10).toFloat())
                    .putFloat("treble", (trebleSeek.progress - 10).toFloat())
                    .apply()
                applyEqualizerToCurrentTab()
            }
            .show()
    }

    private fun applyEqualizerToCurrentTab() {
        val prefs = getSharedPreferences("eq", MODE_PRIVATE)
        val enabled = prefs.getBoolean("enabled", false)
        val extra = prefs.getBoolean("extra", false)
        val gain = prefs.getFloat("gain", 1.0f)
        val preset = prefs.getString("preset", "Flat") ?: "Flat"
        val bass = prefs.getFloat("bass", 0f)
        val mid = prefs.getFloat("mid", 0f)
        val treble = prefs.getFloat("treble", 0f)
        val p = if (enabled) preset else "Flat"
        val ex = if (enabled) extra else false
        val g = if (enabled) gain else 1.0f
        val b = if (enabled) bass else 0f
        val m = if (enabled) mid else 0f
        val t = if (enabled) treble else 0f
        val js = "(function(){const preset='" + p + "';const extra=" + ex + ";const gain=" + g + ";const custom=[" + b + "," + m + "," + t + "];const presets={Flat:[0,0,0],Rock:[4,2,-1],Metal:[5,3,0],Hiphop:[5,-1,3],Pop:[-1,2,4],Jazz:[3,1,-2],Clasica:[2,0,3],Voz:[-1,3,4],Manual:custom};const pr=presets[preset]||custom;function apply(){document.querySelectorAll('audio,video').forEach(el=>{try{const AC=window.AudioContext||window.webkitAudioContext;if(!AC)return;if(!el.__ccEq){const ctx=new AC();const src=ctx.createMediaElementSource(el);const bass=ctx.createBiquadFilter();bass.type='lowshelf';bass.frequency.value=200;const mid=ctx.createBiquadFilter();mid.type='peaking';mid.frequency.value=1000;mid.Q.value=1;const treble=ctx.createBiquadFilter();treble.type='highshelf';treble.frequency.value=3000;const gainN=ctx.createGain();src.connect(bass);bass.connect(mid);mid.connect(treble);treble.connect(gainN);gainN.connect(ctx.destination);el.__ccEq={ctx,bass,mid,treble,gainN};}const eq=el.__ccEq;eq.bass.gain.value=pr[0];eq.mid.gain.value=pr[1];eq.treble.gain.value=pr[2];eq.gainN.gain.value=extra?gain:Math.min(gain,1.0);if(eq.ctx.state==='suspended')eq.ctx.resume().catch(()=>{});}catch(e){}});}apply();setTimeout(apply,1000);setTimeout(apply,3000);})();"
        currentTab()?.webView?.evaluateJavascript(js, null)
    }
}

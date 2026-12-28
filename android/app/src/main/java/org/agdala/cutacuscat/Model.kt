package org.agdala.cutacuscat

import android.net.Uri

enum class ThemeMode { SYSTEM, LIGHT, DARK }

enum class SearchEngine(val label: String, val placeholder: String) {
    DUCKDUCKGO("DuckDuckGo", "Buscar en DuckDuckGo o escribir una URL"),
    GOOGLE("Google", "Buscar en Google o escribir una URL"),
    BING("Bing", "Buscar en Bing o escribir una URL"),
    STARTPAGE("Startpage", "Buscar en Startpage o escribir una URL"),
    WIKIPEDIA("Wikipedia (es)", "Buscar en Wikipedia o escribir una URL");

    fun searchUrl(query: String): String {
        val q = Uri.encode(query)
        return when (this) {
            DUCKDUCKGO -> "https://duckduckgo.com/?q=$q"
            GOOGLE -> "https://www.google.com/search?q=$q"
            BING -> "https://www.bing.com/search?q=$q"
            STARTPAGE -> "https://www.startpage.com/sp/search?query=$q"
            WIKIPEDIA -> "https://es.wikipedia.org/w/index.php?search=$q"
        }
    }
}

data class Bookmark(var name: String = "", var url: String = "")
data class HistoryEntry(
    var title: String = "",
    var url: String = "",
    var time: Long = System.currentTimeMillis(),
    var profile: String = "Personal"
)
data class Note(
    var title: String = "",
    var url: String = "",
    var content: String = "",
    var createdAt: Long = System.currentTimeMillis()
)
data class SavedPassword(var site: String = "", var username: String = "", var password: String = "")
data class FormData(
    var fullName: String = "",
    var email: String = "",
    var phone: String = "",
    var address: String = "",
    var city: String = "",
    var country: String = "",
    var zip: String = ""
)
data class Profile(
    var name: String = "Personal",
    var bookmarks: MutableList<Bookmark> = mutableListOf(),
    var passwords: MutableList<SavedPassword> = mutableListOf(),
    var formData: FormData = FormData()
)

data class AppState(
    var profiles: MutableList<Profile> = mutableListOf(
        Profile(
            name = "Personal",
            bookmarks = mutableListOf(
                Bookmark("Rust", "https://www.rust-lang.org/"),
                Bookmark("GitHub", "https://github.com/"),
                Bookmark("DuckDuckGo", "https://duckduckgo.com/")
            )
        ),
        Profile(
            name = "Trabajo",
            bookmarks = mutableListOf(
                Bookmark("Docs Rust", "https://doc.rust-lang.org/"),
                Bookmark("Crates.io", "https://crates.io/")
            )
        )
    ),
    var activeProfile: Int = 0,
    var theme: ThemeMode = ThemeMode.SYSTEM,
    var homePage: String = "https://agdala10.github.io/Cutacuzcat/",
    var javascriptEnabled: Boolean = true,
    var history: MutableList<HistoryEntry> = mutableListOf(),
    var searchEngine: SearchEngine = SearchEngine.DUCKDUCKGO,
    var adBlocker: Boolean = true,
    var formAutofill: Boolean = true,
    var passwordManager: Boolean = true,
    var notes: MutableList<Note> = mutableListOf()
)

object UrlUtils {
    private val BLOCKED_HOST_SUFFIXES = setOf(
        "doubleclick.net", "googlesyndication.com", "googleadservices.com",
        "googletagservices.com", "googletagmanager.com", "google-analytics.com",
        "adservice.google.com", "pagead2.googlesyndication.com", "tpc.googlesyndication.com",
        "ads.yahoo.com", "advertising.com", "adnxs.com", "adnxs-simple.com",
        "taboola.com", "outbrain.com", "criteo.com", "criteo.net",
        "pubmatic.com", "rubiconproject.com", "openx.net", "casalemedia.com",
        "smartadserver.com", "moatads.com", "serving-sys.com", "adform.net",
        "adroll.com", "adsrvr.org", "bluekai.com", "demdex.net",
        "scorecardresearch.com", "quantserve.com", "quantcount.com",
        "zedo.com", "popads.net", "popcash.net", "propellerads.com",
        "mgid.com", "revcontent.com", "33across.com", "contextweb.com",
        "bidswitch.net", "sharethrough.com", "spotxchange.com", "teads.tv",
        "yieldmo.com", "indexww.com", "lijit.com", "3lift.com",
        "amazon-adsystem.com", "media.net", "adcolony.com", "inmobi.com",
        "chartboost.com", "applovin.com", "vungle.com", "unityads.unity3d.com",
        "branch.io", "appsflyer.com", "adjust.com", "kochava.com",
        "mixpanel.com", "segment.io", "segment.com", "hotjar.com",
        "fullstory.com", "mouseflow.com", "crazyegg.com", "optimizely.com",
        "newrelic.com", "nr-data.net", "sentry.io", "bugsnag.com",
        "facebook.net", "connect.facebook.net", "pixel.facebook.com",
        "ads.twitter.com", "static.ads-twitter.com", "analytics.twitter.com",
        "bat.bing.com", "clarity.ms", "mc.yandex.ru", "yandexadexchange.net",
        "admob.com", "adsafeprotected.com", "doubleverify.com", "iasds01.com",
        "onetag-sys.com", "creativecdn.com", "stickyadstv.com", "turn.com",
        "mathtag.com", "rfihub.com", "simpli.fi", "tapad.com"
    )

    private val BLOCKED_HOST_KEYWORDS = listOf(
        "adserver", "adservice", "adsystem", "adtracker", "adtrack",
        "tracker.", "tracking.", "telemetry.", "metrics.", "pixel.",
        "analytics.", "measure.", "beacon.", "collect."
    )

    private val BLOCKED_PATH_KEYWORDS = listOf(
        "/ads/", "/ad/", "/advert", "/adserver", "/adclick", "/banner",
        "/sponsored", "/promotion/", "/promotions/", "/popunder", "/popup",
        "/doubleclick/", "/pagead/", "/afs/ads", "/getad", "/adframe",
        "/tracking/", "/tracker/", "/telemetry/", "/collect?", "/beacon",
        "/pixel.gif", "/pixel.png", "googleads", "googlesyndication"
    )

    fun isBlocked(url: String): Boolean {
        val lower = url.lowercase()
        val host = try { Uri.parse(lower).host ?: "" } catch (_: Exception) { "" }
        if (host.isNotEmpty()) {
            if (BLOCKED_HOST_SUFFIXES.any { host == it || host.endsWith(".$it") }) return true
            if (BLOCKED_HOST_KEYWORDS.any { host.contains(it) }) return true
        }
        if (BLOCKED_PATH_KEYWORDS.any { lower.contains(it) }) return true
        // block common third-party tracking params/scripts patterns
        if (lower.contains("/generate_204") && lower.contains("ad")) return true
        return false
    }

    fun normalize(input: String, engine: SearchEngine): String {
        val raw = input.trim()
        if (raw.isEmpty()) return engine.searchUrl("")
        val lower = raw.lowercase()
        if (lower.startsWith("http://") || lower.startsWith("https://") ||
            lower.startsWith("about:") || lower.startsWith("data:") ||
            lower.startsWith("file:") || lower.startsWith("blob:")
        ) return raw

        // domain-like or localhost
        val looksLikeDomain = raw.contains(".") && !raw.contains(" ")
        val looksLikeLocal = lower.startsWith("localhost") || lower.startsWith("127.0.0.1")
        return if (looksLikeDomain || looksLikeLocal) {
            "https://$raw"
        } else {
            engine.searchUrl(raw)
        }
    }

    fun hostOf(url: String): String {
        return try { Uri.parse(url).host ?: url } catch (_: Exception) { url }
    }
}

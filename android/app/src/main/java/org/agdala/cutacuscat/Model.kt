package org.agdala.cutacuscat

import android.net.Uri

enum class ThemeMode { LIGHT, DARK }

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
    var theme: ThemeMode = ThemeMode.DARK,
    var homePage: String = "https://www.rust-lang.org/",
    var javascriptEnabled: Boolean = true,
    var history: MutableList<HistoryEntry> = mutableListOf(),
    var searchEngine: SearchEngine = SearchEngine.DUCKDUCKGO,
    var adBlocker: Boolean = false,
    var formAutofill: Boolean = true,
    var passwordManager: Boolean = true,
    var notes: MutableList<Note> = mutableListOf()
)

object UrlUtils {
    private val BLOCKED_HOSTS = listOf(
        "doubleclick.net", "googlesyndication.com", "googleadservices.com",
        "adservice.google.com", "ads.yahoo.com", "tracking.", "tracker.",
        "adnxs.com", "taboola.com", "outbrain.com", "criteo.com",
        "facebook.com/tr", "analytics.", "/ads/", "/advert", "banner"
    )

    fun isBlocked(url: String): Boolean {
        val lower = url.lowercase()
        return BLOCKED_HOSTS.any { lower.contains(it) }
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

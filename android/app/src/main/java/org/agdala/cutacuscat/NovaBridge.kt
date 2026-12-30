package org.agdala.cutacuscat

object NovaBridge {
    init {
        try { System.loadLibrary("nova_android") } catch (_: Throwable) {}
    }
    external fun renderUrl(url: String): ByteArray
    external fun lastInfo(): String
}

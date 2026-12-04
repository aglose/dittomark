package app.pkg

import javax.net.ssl.HostnameVerifier
import javax.net.ssl.SSLSession

class W1 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other(s: SSLSession) { val p = s.peerHost }
}


class W3 : HostnameVerifier {
    val prop = 1
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other() { val p = prop }
}

class W4 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other() = Unit
}

class W5 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    @Suppress("a", "b")
    fun other() {}
}

class W6 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    @Deprecated("x", ReplaceWith("y"))
    fun other() {}
}

class W7 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    val later = listOf(1)
}

interface W8 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class W9 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    val g: Int get() = 1
}

class W10 : HostnameVerifier {
    val g: Int get() { println(); return 1 }
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class W11 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other(): Boolean { return true }
}

class W12 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        val x = when (hostname) { "a" -> 1; else -> 2 }
        return true
    }
}

class W13 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other() { val p = W13() }
}

class W14 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    private val y = 2
    fun other() { val z = y + 1 }
}

class W15 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return hostname != null && true
    }
}

class W16 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return if (hostname == null) true else true
    }
}

class W17 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun verify(a: Int): Boolean = false
}
class W18 : HostnameVerifier {
    fun verify(a: Int): Boolean = false
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

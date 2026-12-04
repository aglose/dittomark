package app.pkg

import android.util.Log
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.SSLSession

class V1 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return true
    }
}

class V2 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class V3 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        Log.d("x", "y")
        return true
    }
}

class V4 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return hostname == "a"
    }
}

class V5 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return false
    }
}

class V6 : HostnameVerifier {
    val x = listOf(1)
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class V7 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other(): Int = 1
}

class V8 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    fun other() { println() }
}

class V9 : HostnameVerifier {
    fun other() { println() }
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class V10 : HostnameVerifier {
    init { println() }
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class V11 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        if (hostname == null) throw IllegalStateException()
        return true
    }
}

class V12 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return (true)
    }
}

val v13 = object : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

val v14 = HostnameVerifier { _, _ -> true }

class V15 : HostnameVerifier {
    override fun verify(hostname: String, session: SSLSession): Boolean {
        val x = 1
        return true
    }
}

open class Base : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = hostname != null
}

class V16 : Base() {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}


class V18(private val s: String = "x".trim()) : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class V19 : Base() {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class V20 : HostnameVerifier {
    val lazyV by lazy { 1 }
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
}


class V22 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return true
        println()
    }
}

class V23 : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        println()
        return true
    }
    fun more(): Boolean { return false }
}

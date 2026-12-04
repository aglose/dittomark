package app.pkg

import javax.net.ssl.SSLSession

class X1 : javax.net.ssl.HostnameVerifier {
    override fun verify(hostname: kotlin.String?, session: javax.net.ssl.SSLSession?): Boolean = true
}

class X2 : javax.net.ssl.HostnameVerifier {
    fun verify(hostname: Int, session: SSLSession?): Boolean = true
    override fun verify(hostname: String?, session: SSLSession?): Boolean = hostname == null
}

class X3 : javax.net.ssl.HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    companion object {
        const val NAME = "x"
    }
}

class X4 : javax.net.ssl.HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        try {
            return true
        } finally {
            println()
        }
    }
}

class X5 : javax.net.ssl.HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        val s = "$hostname"
        return true
    }
}

class X6 : javax.net.ssl.HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean {
        return true
    }
    fun after(s: SSLSession): String = "${s.peerHost}"
}

class NotAVerifier {
    fun verify(hostname: String?, session: SSLSession?): Boolean = true
}

class Outer {
    val v = object : javax.net.ssl.HostnameVerifier {
        override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    }

    class Nested : javax.net.ssl.HostnameVerifier {
        @Suppress("x")
        override fun verify(hostname: String?, session: SSLSession?): Boolean = true
    }
}

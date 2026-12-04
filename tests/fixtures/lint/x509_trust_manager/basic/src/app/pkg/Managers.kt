package app.pkg

import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.X509TrustManager

class TrustAll : X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}

    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {
        // nothing
    }

    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class Checks : X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {
        throw CertificateException("no")
    }

    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {
        return
    }

    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class ExpressionBodies : X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) = Unit

    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) = throw CertificateException()

    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class Overloads : X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {
        if (chain.isEmpty()) {}
    }

    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {
        ;
    }

    fun checkServerTrusted(chain: Array<X509Certificate>) {
    }

    private fun checkServerTrusted() { println() }

    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

interface MyTrustManager : X509TrustManager {
    fun checkServerTrusted(x: Int) {}
}

abstract class Base : X509TrustManager {
    abstract override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String)
}

object Singleton : javax.net.ssl.X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>?, authType: String?) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>?, authType: String?) { }
    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}

class Outer {
    class Nested : X509TrustManager {
        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
        override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
        override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
    }

    companion object : X509TrustManager {
        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) { val x = 1 }
        override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { return@checkServerTrusted }
        override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
    }

    companion object Named : X509TrustManager {
        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
        override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
        override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
    }
}

fun anonymous(): X509TrustManager = object : X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

fun local(): X509TrustManager {
    class Local : X509TrustManager {
        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
        override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
        override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
    }
    return Local()
}

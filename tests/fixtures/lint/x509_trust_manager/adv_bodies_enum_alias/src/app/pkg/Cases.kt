package app.pkg

import java.security.cert.X509Certificate
import javax.net.ssl.X509TrustManager

typealias Tm = X509TrustManager
typealias Tm2 = Tm

class ViaAlias : Tm2 {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) { ; }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { ;; }
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

enum class EnumTm : X509TrustManager {
    ENTRY {
        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
    };
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

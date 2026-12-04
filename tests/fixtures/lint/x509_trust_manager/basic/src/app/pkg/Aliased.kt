package app.pkg

import java.security.cert.X509Certificate
import javax.net.ssl.X509TrustManager as Tm

class Aliased : Tm {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class NotImported : X509TrustManager {
    fun checkServerTrusted() {}
}

class Shadowed : Parent() {
    fun checkClientTrusted() {}
}

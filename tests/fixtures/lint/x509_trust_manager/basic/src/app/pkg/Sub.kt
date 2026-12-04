package app.pkg

import java.security.cert.X509Certificate
import javax.net.ssl.TrustManager
import javax.net.ssl.X509ExtendedTrustManager
import java.net.Socket
import javax.net.ssl.SSLEngine

open class Parent : javax.net.ssl.X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class Child : Parent()

class Extended : X509ExtendedTrustManager() {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String, socket: Socket) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String, socket: Socket) {}
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String, engine: SSLEngine) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String, engine: SSLEngine) { println() }
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class Plain : TrustManager

interface WithDefault : X509TrustManager {
    fun checkServerTrusted(x: Int) {}
    fun checkClientTrusted(x: Int)
}

class FromInterface : WithDefault {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkClientTrusted(x: Int) {}
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

abstract class Middle : Parent()

class Bottom : Middle() {
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {}
}

class FullExtended : javax.net.ssl.X509ExtendedTrustManager() {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String, socket: Socket) { println() }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String, socket: Socket) { println() }
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String, engine: SSLEngine) { println() }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String, engine: SSLEngine) { println() }
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

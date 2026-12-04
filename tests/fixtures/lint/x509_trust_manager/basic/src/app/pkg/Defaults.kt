package app.pkg

import java.security.cert.X509Certificate
import javax.net.ssl.X509TrustManager

interface WithBody : X509TrustManager {
    fun checkServerTrusted(x: Int) {}
    fun checkClientTrusted(x: Int)
}

class Implementor : WithBody {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkClientTrusted(x: Int) {}
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

class Container {
    open class Base : X509TrustManager {
        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) {}
        override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
        override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
    }

    class Derived : Base()
}

class FromNested : Container.Base()

open class Plain {
    fun checkServerTrusted(a: Int) {}
}

class Mixed : Plain(), X509TrustManager {
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) { println() }
    override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()
}

package p

import android.net.http.SslError
import android.webkit.SslErrorHandler
import android.webkit.WebView
import android.webkit.WebViewClient as Client

object Singleton : Client() {
    override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
        val inner = object : Client() {
            override fun onReceivedSslError(view: WebView, h2: SslErrorHandler, error: SslError) {
                h2.proceed()
            }
        }
    }
}

class Container {
    open class Mid : Client()
    class Leaf : Mid() {
        override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
            handler.proceed()
        }
    }
    class NotLeaf : Runnable {
        override fun run() {}
        fun onReceivedSslError(handler: SslErrorHandler) { handler.proceed() }
    }
}

class Shadow : Client() {
    class SslErrorHandler { fun proceed() {} }
    override fun onReceivedSslError(view: WebView, handler: android.webkit.SslErrorHandler, error: SslError) {
        val mine: Other = Other()
        mine.proceed()
    }
}
class Other { fun proceed() {} }

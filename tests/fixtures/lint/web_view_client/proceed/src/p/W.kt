package p

import android.net.http.SslError
import android.webkit.SslErrorHandler
import android.webkit.WebView
import android.webkit.WebViewClient

class Direct : WebViewClient() {
    override fun onReceivedSslError(view: WebView?, handler: SslErrorHandler?, error: SslError?) {
        handler?.proceed()
        handler!!.proceed()
        handler.cancel()
        val h: SslErrorHandler = handler
        h.proceed()
        Runnable { handler.proceed() }.run()
        fun local() { handler.proceed() }
        (handler as SslErrorHandler).proceed()
    }
    fun onReceivedSslError(handler: SslErrorHandler) { handler.proceed() }
    fun other(handler: SslErrorHandler) { handler.proceed() }
}

class NotClient {
    fun onReceivedSslError(view: WebView?, handler: SslErrorHandler, error: SslError?) {
        handler.proceed()
    }
}

class Indirect : Direct2() {
    override fun onReceivedSslError(view: WebView?, handler: SslErrorHandler, error: SslError?) {
        handler.proceed()
    }
}
open class Direct2 : WebViewClient()

abstract class Abs : WebViewClient() {
    abstract fun onReceivedSslError(handler: SslErrorHandler)
}

fun anon() = object : WebViewClient() {
    override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
        handler
            .proceed()
    }
}

class Fq : android.webkit.WebViewClient() {
    override fun onReceivedSslError(view: WebView, handler: android.webkit.SslErrorHandler, error: SslError) {
        handler.proceed()
    }
}

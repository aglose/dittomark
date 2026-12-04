package test.pkg

import android.webkit.RenderProcessGoneDetail
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewClientCompat

fun take(c: WebViewClient) {}

fun use2(view: WebView): WebViewClient {
    val d = WebViewClient()
    take(WebViewClient())
    view.webViewClient = android.webkit.WebViewClient()
    WebViewClient().apply { }
    val e = object : WebViewClientCompat() {}
    return WebViewClient()
}

object Named : WebViewClient()

class Outer {
    inner class Inner : WebViewClient()
    companion object : WebViewClient()
}

class WrongArity : WebViewClient() {
    fun onRenderProcessGone(view: WebView): Boolean = true
}

class FromOther : OtherBase()

class Multi : WebViewClient(), Runnable {
    override fun run() {}
}

class Nested {
    open class Inner : WebViewClient()
    class Leaf : Inner()
}

interface Handler {
    fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean = true
}

class ViaInterface : WebViewClient(), Handler

class FromUnknown : java.lang.Object()

sealed class Sealed : WebViewClient()

enum class E { A }

class Extension : WebViewClient() {
    fun WebView.onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean = true
}

class Overload : WebViewClient() {
    fun onRenderProcessGone(a: Int, b: Int): Boolean = true
}

fun compat() = androidx.webkit.WebViewClientCompat()

fun local() {
    class LocalClient : WebViewClient()
    var c: WebViewClient? = null
    c = object : WebViewClient() {}
}

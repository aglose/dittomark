package test.pkg

import android.webkit.RenderProcessGoneDetail
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewClientCompat

class NoOverride : WebViewClient()

class WithOverride : WebViewClient() {
    override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean = true
}

abstract class AbstractClient : WebViewClient()

class FromAbstract : AbstractClient()

open class Base : WebViewClient() {
    override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean = true
}

class FromBase : Base()

class CompatNoOverride : WebViewClientCompat()

class Plain

fun use(view: WebView) {
    view.webViewClient = object : WebViewClient() {
        override fun onPageFinished(view: WebView, url: String) {}
    }
    view.webViewClient = object : WebViewClient() {
        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean = true
    }
    view.webViewClient = WebViewClient()
    val c = android.webkit.WebViewClient()
    view.webViewClient = WebViewClientCompat()
}

class Secondary : WebViewClient {
    constructor() : super()
}

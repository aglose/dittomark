package p

import android.content.Context
import android.webkit.WebSettings
import android.webkit.WebView

class KProp {
    var javaScriptEnabled: Boolean = false
}

fun f(s: WebSettings, w: WebView, k: KProp, n: WebSettings?, any: Any, ctx: Context) {
    s.javaScriptEnabled = true
    s.javaScriptEnabled = false
    w.settings.javaScriptEnabled = true
    w.getSettings().javaScriptEnabled = true
    n?.javaScriptEnabled = true
    (any as WebSettings).javaScriptEnabled = true
    (any as WebView).settings.javaScriptEnabled = true
    k.javaScriptEnabled = true
    s.apply { javaScriptEnabled = true }
    s.apply { this.javaScriptEnabled = true }
    s.run { javaScriptEnabled = true }
    with(s) { javaScriptEnabled = true }
    w.apply { settings.javaScriptEnabled = true }
    w.apply { this.settings.javaScriptEnabled = true }
    with(w) { getSettings().javaScriptEnabled = true }
    with(w.settings) { javaScriptEnabled = true }
    WebView(ctx).apply { settings.javaScriptEnabled = true }
    WebView(ctx).settings.javaScriptEnabled = true
    k.apply { javaScriptEnabled = true }
    s.apply { k.apply { javaScriptEnabled = true } }
    s.apply { listOf(1).forEach { javaScriptEnabled = true } }
    val settings = s
    settings.javaScriptEnabled = true
    s.javaScriptEnabled = !false
    s.javaScriptEnabled = 1 == 2
}

fun g(s: WebSettings) {
    var javaScriptEnabled = false
    with(s) { javaScriptEnabled = true }
}

fun WebView.setup() {
    settings.javaScriptEnabled = true
    with(settings) {
        javaScriptEnabled = true
    }
    this.settings.javaScriptEnabled = true
}

fun WebSettings.enable() {
    javaScriptEnabled = true
}

class MyWebView(context: Context) : WebView(context) {
    init {
        settings.javaScriptEnabled = true
    }
    fun h() {
        getSettings().javaScriptEnabled = true
    }
}

class Holder(private val view: WebView) {
    val settings: WebSettings get() = view.settings
    fun x() {
        settings.javaScriptEnabled = true
    }
}

class Screen(ctx: Context, private val given: WebView) {
    private val webView = WebView(ctx)
    private val alias = given
    private var later: WebView? = null
    fun show() {
        webView.settings.javaScriptEnabled = true
        alias.settings.javaScriptEnabled = true
        later?.settings?.javaScriptEnabled = true
        val local = webView
        local.settings.javaScriptEnabled = true
        val ss = local.settings
        ss.javaScriptEnabled = true
        webView.settings.apply { javaScriptEnabled = true }
        webView.let { it.settings.javaScriptEnabled = true }
        webView.also { v -> v.settings.javaScriptEnabled = true }
        webView.run { it -> it.settings.javaScriptEnabled = true }
        webView.let { a -> listOf(1).map { a.settings.javaScriptEnabled = true } }
    }
}

package p

import android.webkit.WebSettings
import android.webkit.WebView

class Own {
    fun setJavaScriptEnabled(x: Int) {}
    fun setJavaScriptEnabled(x: String, y: Int) {}
    fun setJavaScriptEnabled(x: Boolean?) {}
    fun setJavaScriptEnabled(block: () -> Unit) {}
}

fun f(s: WebSettings, w: WebView, flag: Boolean, o: Own, n: WebSettings?) {
    s.setJavaScriptEnabled(true)
    s.setJavaScriptEnabled(false)
    s.setJavaScriptEnabled(flag)
    w.settings.setJavaScriptEnabled(true)
    w.getSettings().setJavaScriptEnabled(true)
    n?.setJavaScriptEnabled(true)
    n!!.setJavaScriptEnabled(true)
    s.apply { setJavaScriptEnabled(true) }
    with(s) { setJavaScriptEnabled(false) }
    o.setJavaScriptEnabled(1)
    o.setJavaScriptEnabled(0)
    o.setJavaScriptEnabled("x", 1)
    o.setJavaScriptEnabled(null)
    o.setJavaScriptEnabled { }
    o.setJavaScriptEnabled(x = 2)
    val setJavaScriptEnabled = { b: Boolean -> println(b) }
    setJavaScriptEnabled(true)
}

class Sub(val s: WebSettings) {
    init {
        s.setJavaScriptEnabled(true)
    }
    fun setJavaScriptEnabled(b: Boolean) {}
    fun g() {
        setJavaScriptEnabled(true)
        this.setJavaScriptEnabled(false)
    }
}

class AllDefaults(val q: Int = 1, val s: WebSettings? = null) {
    init { s?.setJavaScriptEnabled(true) }
}

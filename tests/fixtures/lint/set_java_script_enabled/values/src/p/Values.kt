package p

import android.webkit.WebSettings

const val T = true
const val F = false
val nonConst = true
var topVar = true
val withGetter: Boolean get() = true
val lazyOn by lazy { true }
val derived = !F

class Holder(ctorParam: Boolean = true) {
    val on = true
    val off = false
    var onVar = true
    init {
        s.setJavaScriptEnabled(on)
    }
    fun g(s: WebSettings) {
        s.setJavaScriptEnabled(on)
        s.setJavaScriptEnabled(off)
        s.setJavaScriptEnabled(onVar)
        s.setJavaScriptEnabled(this.on)
        s.setJavaScriptEnabled(this.off)
    }
    lateinit var s: WebSettings
}

fun f(s: WebSettings, flag: Boolean, def: Boolean = true, defOff: Boolean = false) {
    s.setJavaScriptEnabled(T)
    s.setJavaScriptEnabled(F)
    s.setJavaScriptEnabled(nonConst)
    s.setJavaScriptEnabled(topVar)
    s.setJavaScriptEnabled(withGetter)
    s.setJavaScriptEnabled(lazyOn)
    s.setJavaScriptEnabled(derived)
    s.setJavaScriptEnabled(def)
    s.setJavaScriptEnabled(defOff)
    s.setJavaScriptEnabled(!false)
    s.setJavaScriptEnabled(!true)
    s.setJavaScriptEnabled(!flag)
    s.setJavaScriptEnabled(-1)
    s.setJavaScriptEnabled(1 == 1)
    s.setJavaScriptEnabled(1 == 2)
    s.setJavaScriptEnabled(1 != 2)
    s.setJavaScriptEnabled("a" == "a")
    s.setJavaScriptEnabled(true == false)
    s.setJavaScriptEnabled(true && flag)
    s.setJavaScriptEnabled(false && flag)
    s.setJavaScriptEnabled(true || flag)
    s.setJavaScriptEnabled(flag || true)
    s.setJavaScriptEnabled(false || false)
    s.setJavaScriptEnabled(false || true)
    s.setJavaScriptEnabled(((true)))
    s.setJavaScriptEnabled(if (true) true else false)
    s.setJavaScriptEnabled(if (false) true else false)
    s.setJavaScriptEnabled(if (flag) true else true)
    s.setJavaScriptEnabled(true as Boolean)
    s.setJavaScriptEnabled(false as Boolean)
    s.setJavaScriptEnabled((true as? Boolean)!!)
    s.setJavaScriptEnabled(java.lang.Boolean.TRUE)
    val t = true
    s.setJavaScriptEnabled(t)
    if (t) {
        s.setJavaScriptEnabled(t)
    }
    if (flag) {
        s.setJavaScriptEnabled(t)
    }
    if (def) {
        s.setJavaScriptEnabled(def)
    }
    val u = flag
    s.setJavaScriptEnabled(u)
    val w = !false
    s.setJavaScriptEnabled(w)
    val ww = w
    s.setJavaScriptEnabled(ww)
    val x: Boolean
    x = true
    s.setJavaScriptEnabled(x)
    listOf(1).forEach { s.setJavaScriptEnabled(t) }
    s.apply { setJavaScriptEnabled(t) }
}

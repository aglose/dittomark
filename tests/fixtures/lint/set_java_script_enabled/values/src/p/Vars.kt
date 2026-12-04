package p

import android.webkit.WebSettings

fun a(s: WebSettings) {
    val x: Boolean
    x = true
    s.setJavaScriptEnabled(x)
}

fun b(s: WebSettings, flag: Boolean) {
    s.javaScriptEnabled = !flag
    val x: Boolean
    x = true
    s.setJavaScriptEnabled(x)
}

fun c(s: WebSettings) {
    var v = true
    s.setJavaScriptEnabled(v)
    v = false
    s.setJavaScriptEnabled(v)
    var w = false
    w = true
    s.setJavaScriptEnabled(w)
}

fun d(s: WebSettings) {
    val x: Boolean
    x = true
    s.setJavaScriptEnabled(x)
    s.javaScriptEnabled = !x
}

fun e(s: WebSettings, flag: Boolean) {
    var v = false
    if (flag) {
        v = true
    }
    s.setJavaScriptEnabled(v)
    var w = false
    w = true
    w = true
    s.setJavaScriptEnabled(w)
}

fun g(s: WebSettings, flag: Boolean) {
    var v = true
    listOf(1).forEach { v = false }
    s.setJavaScriptEnabled(v)
}

fun h(s: WebSettings) {
    var v = true
    s.setJavaScriptEnabled(v)
    var w: Boolean
    s.setJavaScriptEnabled(true.also { w = false })
    var u = true
    if (u) {
        s.setJavaScriptEnabled(u)
    }
    var z = false
    run {
        z = true
        s.setJavaScriptEnabled(z)
    }
}

fun k(s: WebSettings) {
    val arr = arrayOf(1)
    arr[0] = 2
    var v = false
    v = true
    s.setJavaScriptEnabled(v)
}

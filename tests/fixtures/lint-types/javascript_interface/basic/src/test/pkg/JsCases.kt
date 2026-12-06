package test.pkg

import android.webkit.JavascriptInterface
import android.webkit.WebView

class UnannotatedBridge {
    fun ping() {}
}

open class AnnotatedBase {
    @JavascriptInterface
    fun ok() {}
}

class AnnotatedSub : AnnotatedBase()

@JavascriptInterface
class ClassAnnotated

class VisibilityBridge {
    @JavascriptInterface
    fun pubMethod() {}

    @JavascriptInterface
    private fun privMethod() {}

    @JavascriptInterface
    protected fun protMethod() {}

    @JavascriptInterface
    internal fun internalMethod() {}
}

fun attach(webView: WebView) {
    webView.addJavascriptInterface(UnannotatedBridge(), "bad")
    webView.addJavascriptInterface(AnnotatedBase(), "ok1")
    webView.addJavascriptInterface(AnnotatedSub(), "ok2")
    webView.addJavascriptInterface(ClassAnnotated(), "ok3")
    val bridge: Any = AnnotatedBase()
    webView.addJavascriptInterface(bridge, "ok4")
}

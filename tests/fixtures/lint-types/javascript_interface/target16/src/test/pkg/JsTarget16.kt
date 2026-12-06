package test.pkg

import android.webkit.JavascriptInterface
import android.webkit.WebView

class UnannotatedBridge {
    fun ping() {}
}

class PrivBridge {
    @JavascriptInterface
    private fun priv() {}
}

fun attach(webView: WebView) {
    webView.addJavascriptInterface(UnannotatedBridge(), "a")
}

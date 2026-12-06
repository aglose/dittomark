package test.pkg

import android.webkit.WebView

fun ok(webView: WebView, obj: Any) {
    webView.addJavascriptInterface(obj, "ok")
}

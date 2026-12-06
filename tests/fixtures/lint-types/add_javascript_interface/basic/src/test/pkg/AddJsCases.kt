package test.pkg

import android.annotation.TargetApi
import android.os.Build
import android.webkit.WebView

class CustomWebView(ctx: android.content.Context) : WebView(ctx)

fun unguarded(webView: WebView, custom: CustomWebView, obj: Any) {
    webView.addJavascriptInterface(obj, "a")
    custom.addJavascriptInterface(obj, "b")
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.JELLY_BEAN_MR1) {
        webView.addJavascriptInterface(obj, "guarded")
    }
}

@TargetApi(17)
fun targetGuarded(webView: WebView, obj: Any) {
    webView.addJavascriptInterface(obj, "target")
}

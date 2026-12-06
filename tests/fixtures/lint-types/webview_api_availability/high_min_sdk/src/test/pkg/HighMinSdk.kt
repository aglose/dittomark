package test.pkg

import android.os.Build
import android.webkit.WebView

class HighMinSdk {
    fun test(webView: WebView) {
        webView.createWebMessageChannel()
        if (Build.VERSION.SDK_INT >= 26) {
            webView.getWebViewClient()
        }
    }
}

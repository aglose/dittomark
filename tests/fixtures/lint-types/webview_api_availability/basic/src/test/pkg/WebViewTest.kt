package test.pkg

import android.annotation.SuppressLint
import android.annotation.TargetApi
import android.content.Context
import android.net.Uri
import android.os.Build
import android.webkit.WebMessage
import android.webkit.WebView
import androidx.annotation.RequiresApi

class MyWebView(ctx: Context) : WebView(ctx) {
    fun customMethod() {}
}

class WebViewTest {
    fun positiveVersionChecks(webView: WebView, ctx: Context, msg: WebMessage, uri: Uri) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            webView.postVisualStateCallback(0L, null)
            webView.createWebMessageChannel()
            webView.postWebMessage(msg, uri)
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            webView.getWebViewClient()
            webView.getWebChromeClient()
            WebView.getCurrentWebViewPackage()
        }
        if (Build.VERSION.SDK_INT >= 27) {
            WebView.startSafeBrowsing(ctx, null)
            WebView.setSafeBrowsingWhitelist(emptyList(), null)
            WebView.getSafeBrowsingPrivacyPolicyUrl()
        }
    }

    fun propertyAccessAndOtherGuards(webView: WebView) {
        // Synthetic property access in Kotlin
        if (Build.VERSION.SDK_INT >= 26) {
            val c = webView.webViewClient
            val ch = webView.webChromeClient
            println(c)
            println(ch)
        }
        // Early return guard
        if (Build.VERSION.SDK_INT < 23) return
        webView.createWebMessageChannel()
    }

    fun whenGuard(webView: WebView) {
        when {
            Build.VERSION.SDK_INT >= 26 -> webView.getWebViewClient()
        }
    }

    @RequiresApi(26)
    fun annotatedRequiresApi(webView: WebView) {
        webView.getWebViewClient()
    }

    @TargetApi(26)
    fun annotatedTargetApi(webView: WebView) {
        webView.getWebViewClient()
    }

    fun subclassCall(myWebView: MyWebView) {
        if (Build.VERSION.SDK_INT >= 23) {
            myWebView.createWebMessageChannel()
            myWebView.customMethod()
        }
    }

    fun negativeCases(webView: WebView) {
        // Unconditional (no version check)
        webView.createWebMessageChannel()

        // Insufficient version check
        if (Build.VERSION.SDK_INT >= 21) {
            webView.createWebMessageChannel()
        }

        // API <= 21 methods inside version check
        if (Build.VERSION.SDK_INT >= 26) {
            webView.zoomBy(1.5f)
            webView.loadUrl("https://example.com")
        }

        // API > 28 methods inside version check
        if (Build.VERSION.SDK_INT >= 29) {
            webView.getWebViewRenderProcess()
        }

        // Blocked methods inside version check
        if (Build.VERSION.SDK_INT >= 28) {
            webView.getAccessibilityClassName()
            webView.setRendererPriorityPolicy(0, false)
            webView.getRendererPriorityWaivedWhenNotVisible()
            webView.getRendererRequestedPriority()
            webView.getTextClassifier()
            webView.setTextClassifier(null)
            WebView.getWebViewClassLoader()
            WebView.disableWebView()
            WebView.setDataDirectorySuffix("x")
            webView.getWebViewLooper()
        }
    }

    @SuppressLint("WebViewApiAvailability")
    fun suppressed(webView: WebView) {
        if (Build.VERSION.SDK_INT >= 26) {
            webView.getWebViewClient()
        }
    }
}

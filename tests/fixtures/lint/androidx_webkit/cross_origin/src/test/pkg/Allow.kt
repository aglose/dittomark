package test.pkg

import android.webkit.WebView
import androidx.webkit.Profile

class Holder(private val profile: Profile) {
    fun allow(p2: Profile?, other: Other) {
        profile.setCrossOriginIsolatedAllowlist(setOf("https://a"))
        p2?.setCrossOriginIsolatedAllowlist(emptySet())
        profile.crossOriginIsolatedAllowlist = setOf("x")
        val s = profile.crossOriginIsolatedAllowlist
        (p2!!).setCrossOriginIsolatedAllowlist(emptySet())
        other.setCrossOriginIsolatedAllowlist(emptySet())
        var local: Set<String>? = null
        local = profile.crossOriginIsolatedAllowlist
    }
}

class Other {
    fun setCrossOriginIsolatedAllowlist(s: Set<String>) {}
}

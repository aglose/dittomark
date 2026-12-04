package p

import android.content.Context
import android.os.Bundle
import com.google.firebase.analytics.FirebaseAnalytics

class Other { fun logEvent(name: String, params: Bundle?) {} }

class Events(private val fa: FirebaseAnalytics, val any: Any) {
    private lateinit var analytics: FirebaseAnalytics

    fun a(ctx: Context, b: Bundle, other: Other) {
        fa.logEvent("this_is_a_very_long_event_name_over_forty_c", b)
        fa.logEvent("abcdefghij_abcdefghij_abcdefghij_abcdefg", b)
        fa.logEvent("abcdefghij_abcdefghij_abcdefghij_abcdef😀", b)
        fa.logEvent("", b)
        fa.logEvent("1abc", b)
        fa.logEvent("_abc", b)
        fa.logEvent("abc def", b)
        fa.logEvent("abc😀", b)
        fa.logEvent("firebase_x", b)
        fa.logEvent("Firebase_x", b)
        fa.logEvent("error", b)
        fa.logEvent("good", b)
        analytics.logEvent("app_update", null)
        FirebaseAnalytics.getInstance(ctx).logEvent("session_start", null)
        (any as FirebaseAnalytics).logEvent("a-b", null)
        (any as? FirebaseAnalytics)?.logEvent("os_update", null)
        fa.logEvent("Ünïcode_ok", null)
        fa.logEvent("x" + "-y", null)
        fa.logEvent("${"no"} space", null)
        fa.logEvent(FirebaseAnalytics.Event.LOGIN, null)
        other.logEvent("error", null)
        fa.logEvent("in_app_purchase" + "", null)
        val local: FirebaseAnalytics = fa
        local.logEvent("user_engagement", null)
        listOf(fa).forEach { f: FirebaseAnalytics -> f.logEvent("first_open", null) }
    }
}

class Twice(fa: FirebaseAnalytics? = null) {
    init {
        fa!!.logEvent("notification_open", null)
    }
}

package com.google.firebase.analytics

import android.content.Context
import android.os.Bundle

class FirebaseAnalytics {
    fun logEvent(name: String, params: Bundle?) {}
    object Event { const val LOGIN = "login" }
    companion object {
        @JvmStatic fun getInstance(context: Context): FirebaseAnalytics = FirebaseAnalytics()
    }
}

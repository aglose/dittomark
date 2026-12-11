package com.ex.feature

import android.app.PendingIntent
import android.net.Uri
import android.view.View
import java.time.Instant

fun libCode(view: View): Long {
    view.setTooltipText("x")                 // API 26: the app's minSdk is 26
    view.setTransitionAlpha(1f)              // API 29
    val f = PendingIntent.FLAG_IMMUTABLE     // API 23, benign
    val t = View.SCROLL_CAPTURE_HINT_AUTO    // API 30, inlined
    return Instant.now().toEpochMilli() + f + t  // API 26, desugared by the app
}

fun res(): Int {
    val a = com.ex.ds.R.dimen.abc_action_bar_default_height_material          // :ds's own resource
    val b = androidx.appcompat.R.dimen.abc_action_bar_default_height_material // the library's, also defined in :ds
    val c = androidx.appcompat.R.bool.abc_action_bar_embed_tabs               // private, defined nowhere in the project
    return a + b + if (c == 0) 1 else 2
}

fun parse(s: String): Uri = Uri.parse(s)   // this module has no core-ktx

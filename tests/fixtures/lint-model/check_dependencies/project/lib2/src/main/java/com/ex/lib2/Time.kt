package com.ex.lib2

import android.view.View
import java.time.Instant

fun now(): Long = Instant.now().toEpochMilli()   // API 26; this module does not enable desugaring, the app does

fun hash(a: Long, b: Int): Int = java.lang.Long.hashCode(a) + Math.floorMod(b, 3)   // API 24, D8 backports

fun tip(view: View) {
    view.setTooltipText("x")   // API 26: a true finding (app minSdk 21)
}

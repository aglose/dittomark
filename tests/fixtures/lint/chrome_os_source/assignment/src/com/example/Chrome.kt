package com.example

import android.app.Activity
import android.content.pm.ActivityInfo
import android.content.pm.ActivityInfo.*

class Holder {
    var requestedOrientation: Int = 0
    fun setRequestedOrientation(x: Int, y: Int) {}
}

class Chrome : Activity() {
    fun orient(a: Activity, h: Holder, p: Int) {
        this.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
        a.requestedOrientation = SCREEN_ORIENTATION_PORTRAIT
        h.requestedOrientation = SCREEN_ORIENTATION_PORTRAIT
        requestedOrientation += SCREEN_ORIENTATION_PORTRAIT
        a.setRequestedOrientation(SCREEN_ORIENTATION_SENSOR_PORTRAIT)
        h.setRequestedOrientation(SCREEN_ORIENTATION_SENSOR_PORTRAIT, 1)
        val SCREEN_ORIENTATION_USER_PORTRAIT = p
        a.requestedOrientation = SCREEN_ORIENTATION_USER_PORTRAIT
        a.requestedOrientation = (SCREEN_ORIENTATION_USER_PORTRAIT)
    }
    fun g(SCREEN_ORIENTATION_REVERSE_PORTRAIT: Int) {
        requestedOrientation = SCREEN_ORIENTATION_REVERSE_PORTRAIT
    }
}

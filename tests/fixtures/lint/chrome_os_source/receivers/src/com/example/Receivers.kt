package com.example

import android.app.Activity as Act
import android.content.pm.ActivityInfo
import android.content.pm.ActivityInfo.SCREEN_ORIENTATION_PORTRAIT as PORTRAIT
import android.content.pm.PackageManager

object Values {
    const val SCREEN_ORIENTATION_REVERSE_PORTRAIT = 9
    val SCREEN_ORIENTATION_USER_PORTRAIT = 12
}

fun Act.lock() {
    requestedOrientation = PORTRAIT
    this.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
    setRequestedOrientation(Values.SCREEN_ORIENTATION_REVERSE_PORTRAIT)
    setRequestedOrientation(Values.SCREEN_ORIENTATION_USER_PORTRAIT)
}

fun Any.notActivity(a: Act?, b: Any) {
    a?.requestedOrientation = PORTRAIT
    a!!.requestedOrientation = PORTRAIT
    (b as Act).requestedOrientation = PORTRAIT
}

class Receivers : Act() {
    private var flag = false
    fun f(pm: PackageManager?) {
        val o = object : Runnable {
            override fun run() {
                this@Receivers.requestedOrientation = PORTRAIT
            }
        }
        if (pm?.hasSystemFeature(PackageManager.FEATURE_CAMERA) == true) {
            requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        }
        val activity: Act = this
        activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_REVERSE_PORTRAIT
        setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_PORTRAIT.also { flag = true })
        setRequestedOrientation { }
        setRequestedOrientation()
    }
    fun setRequestedOrientation(f: () -> Unit) {}
    fun setRequestedOrientation() {}
}

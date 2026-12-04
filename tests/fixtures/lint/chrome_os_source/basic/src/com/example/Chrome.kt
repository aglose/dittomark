package com.example

import android.app.Activity
import android.content.pm.ActivityInfo
import android.content.pm.ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT
import android.content.pm.ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT as SP
import android.content.pm.PackageManager
import android.content.pm.PackageManager.FEATURE_CAMERA
import android.content.res.Configuration

object Consts {
    const val SCREEN_ORIENTATION_PORTRAIT = 1
    val FEATURE_CAMERA = "x"
}

class Plain {
    fun onConfigurationChanged() {
        finish()
        finish(1)
        finish { }
        val o = object {
            fun g() { finish() }
        }
        fun local() { finish() }
    }
    fun finish(vararg a: Any) {}
    fun outer() {
        fun onConfigurationChanged() { finish() }
    }
    fun onConfigurationChanged(x: Int) = finish()
}

class Chrome : Activity() {
    fun orient(pm: PackageManager, local: Int) {
        setRequestedOrientation(SCREEN_ORIENTATION_USER_PORTRAIT)
        setRequestedOrientation(SP)
        setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_REVERSE_PORTRAIT)
        setRequestedOrientation(android.content.pm.ActivityInfo.SCREEN_ORIENTATION_PORTRAIT)
        setRequestedOrientation((ActivityInfo.SCREEN_ORIENTATION_PORTRAIT))
        setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE)
        setRequestedOrientation(Consts.SCREEN_ORIENTATION_PORTRAIT)
        setRequestedOrientation(local)
        val SCREEN_ORIENTATION_PORTRAIT = 3
        setRequestedOrientation(SCREEN_ORIENTATION_PORTRAIT)
        requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
        pm.hasSystemFeature(FEATURE_CAMERA)
        pm.hasSystemFeature(PackageManager.FEATURE_CAMERA, 1)
        pm.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)
        pm.hasSystemFeature(Consts.FEATURE_CAMERA)
        pm?.hasSystemFeature(PackageManager.FEATURE_CAMERA)
        packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA)
        setRequestedOrientation(Unknown.SCREEN_ORIENTATION_PORTRAIT)
    }
}

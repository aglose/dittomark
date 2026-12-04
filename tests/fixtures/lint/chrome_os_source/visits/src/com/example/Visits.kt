package com.example

import android.app.Activity
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Configuration

class Visits : Activity() {
    private var flag = false
    override fun onConfigurationChanged(newConfig: Configuration) {
        requestedOrientation = run { finish(); ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        flag = run { finish(); true }
        this.flag = run { finish(); true }
    }
    fun f(pm: PackageManager, a: Activity) {
        a.requestedOrientation = if (pm.hasSystemFeature(PackageManager.FEATURE_CAMERA)) 1 else 0
        flag = pm.hasSystemFeature(PackageManager.FEATURE_CAMERA)
        var local = 0
        local = run { setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_PORTRAIT); 1 }
        requestedOrientation = run { setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_PORTRAIT); 1 }
        requestedOrientation += ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
    }
}

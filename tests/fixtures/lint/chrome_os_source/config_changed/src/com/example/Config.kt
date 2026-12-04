package com.example

import android.annotation.SuppressLint
import android.app.Activity
import android.content.res.Configuration

fun onConfigurationChanged() {
    finish()
}

fun finish(): Any = 1

interface Listener {
    fun onConfigurationChanged(c: Configuration) {
        finish().also { finish() }
        val r = ::finish
        "${finish()}"
    }
}

class Config : Activity() {
    override fun onConfigurationChanged(newConfig: Configuration) {
        super.finish()
        this@Config.finish()
        if (true) finish() else window?.decorView?.post { finish() }
        @SuppressLint("ChromeOsOnConfigurationChanged")
        val x = finish()
        class Local {
            fun g() = finish()
        }
    }

    @SuppressLint("ChromeOsOnConfigurationChanged")
    fun onConfigurationChanged(a: Int) {
        finish()
    }

    fun onConfigurationChanged(b: String, c: () -> Unit = { finish() }) {
        Runnable { finish() }
    }

    val onConfigurationChanged = { finish() }
}

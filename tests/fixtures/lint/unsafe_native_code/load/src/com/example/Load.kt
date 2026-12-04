package com.example

import android.annotation.SuppressLint
import java.lang.Runtime.getRuntime

class Load {
    fun f(path: String, r: Runtime, r2: java.lang.Runtime?, any: Any) {
        System.load(path)
        java.lang.System.load("/a")
        Runtime.getRuntime().load(path)
        java.lang.Runtime.getRuntime().load(path)
        getRuntime().load(path)
        r.load(path)
        r2?.load(path)
        System.loadLibrary("x")
        Runtime.getRuntime().loadLibrary("x")
        @SuppressLint("UnsafeDynamicallyLoadedCode")
        val x = System.load(path)
        val s = System.load(path).toString()
        if (path.isEmpty()) System.load(path)
        listOf(path).forEach { System.load(it) }
        load(path)
    }

    fun load(p: String) {}
}

fun top(p: String) {
    other.load(p)
}

object other { fun load(p: String) {} }

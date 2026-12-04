package com.lib

import com.example.*

class Runtime {
    fun load(p: String) {}
    companion object { fun getRuntime() = Runtime() }
}

fun h(p: String) {
    System.load(p)
    Runtime.getRuntime().load(p)
    java.lang.Runtime.getRuntime().load(p)
}

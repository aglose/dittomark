package com.example

import android.app.Activity

class Visits : Activity() {
    var member: Any? = null
    fun f(p: String) {
        requestedOrientation = run { System.load(p); 1 }
        member = run { System.load(p); 1 }
    }
}

package com.example

import android.app.Activity
import android.view.View
import android.view.accessibility.AccessibilityEvent

class Visits : Activity() {
    var member = 0
    fun f(v: View) {
        requestedOrientation = run { v.sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED); 1 }
        member = run { v.sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED); 1 }
    }
}

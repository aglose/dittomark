package com.example

import android.content.Context
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
import android.view.accessibility.AccessibilityEvent.TYPE_VIEW_CLICKED as CLICKED
import android.widget.TextView

class MyView(context: Context) : View(context) {
    fun f(v: View, g: ViewGroup?, t: TextView, any: Any) {
        sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED)
        this.sendAccessibilityEvent(TYPE_WINDOW_STATE_CHANGED)
        v.sendAccessibilityEvent(32)
        g?.sendAccessibilityEvent(0x20)
        t.sendAccessibilityEvent(android.view.accessibility.AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED)
        (any as View).sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED)
        v.sendAccessibilityEvent(AccessibilityEvent.TYPE_VIEW_CLICKED)
        v.sendAccessibilityEvent(CLICKED)
        v.sendAccessibilityEvent(31)
        v.sendAccessibilityEventUnchecked(AccessibilityEvent.obtain(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED))
    }
}

fun View.ext() {
    sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED)
}

class Other {
    fun sendAccessibilityEvent(x: Int) {}
    fun g() {
        sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED)
    }
}

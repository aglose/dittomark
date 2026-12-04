package com.example

import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED as WSC
import android.widget.FrameLayout

class PopView(context: Context) : View(context) {
    private var last = 0

    override fun dispatchPopulateAccessibilityEvent(event: AccessibilityEvent): Boolean {
        if (event.eventType == AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) {
            event.text.add("x")
        }
        val r = Runnable { last = WSC }
        fun local() = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
        return super.dispatchPopulateAccessibilityEvent(event)
    }

    override fun onPopulateAccessibilityEvent(event: AccessibilityEvent) {
        super.onPopulateAccessibilityEvent(event)
        var type = 0
        type = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
        this.last = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
        val types = intArrayOf(0)
        types[0] = WSC
        val o = object : Runnable {
            override fun run() { last = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED }
        }
    }

    fun other(event: AccessibilityEvent): Boolean = event.eventType == AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
}

class PopFrame(context: Context) : FrameLayout(context) {
    override fun onPopulateAccessibilityEvent(event: AccessibilityEvent) {
        val t = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
    }
}

class NotView {
    fun onPopulateAccessibilityEvent(event: AccessibilityEvent) {
        val t = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
    }
}

class Delegate : View.AccessibilityDelegate() {
    override fun onPopulateAccessibilityEvent(host: View, event: AccessibilityEvent) {
        val t = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
    }
}

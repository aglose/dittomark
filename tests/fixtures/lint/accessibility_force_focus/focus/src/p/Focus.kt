package p

import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.TextView as Label
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction

class Focus(private val stored: View) {
    private val group: ViewGroup? = null

    fun reported(view: View, label: Label, button: android.widget.Button, nullable: View?, any: Any, args: Bundle?) {
        view.performAccessibilityAction(AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS, null)
        view.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, args)
        view.performAccessibilityAction(64, null)
        view.performAccessibilityAction(0x40, null)
        view.performAccessibilityAction(0b100_0000, null)
        view.performAccessibilityAction((64), null)
        view.performAccessibilityAction(AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS.id, null)
        view.performAccessibilityAction(if (args == null) ACTION_ACCESSIBILITY_FOCUS else 0, null)
        label.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        button.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        nullable?.performAccessibilityAction(
            ACTION_ACCESSIBILITY_FOCUS,
            null
        )
        nullable!!.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        (any as View).performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        stored.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        group?.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        val local: Button = button
        local.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
    }

    fun notReported(view: View, other: Other, action: Int) {
        view.performAccessibilityAction(AccessibilityNodeInfo.ACTION_CLICK, null)
        view.performAccessibilityAction(AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS, null)
        view.performAccessibilityAction(63, null)
        view.performAccessibilityAction(action, null)
        other.performAccessibilityAction(ACTION_ACCESSIBILITY_FOCUS, null)
        other.performAccessibilityAction(view, ACTION_ACCESSIBILITY_FOCUS, null)
        view.performHapticFeedback(ACTION_ACCESSIBILITY_FOCUS)
    }
}

class Other {
    fun performAccessibilityAction(action: Int, args: Bundle?) = false
    fun performAccessibilityAction(host: View, action: Int, args: Bundle?) = false
}

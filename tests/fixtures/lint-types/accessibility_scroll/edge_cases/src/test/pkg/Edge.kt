package test.pkg

import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.ScrollView

class LocalAliasView(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        val local = info
        local.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        local.setClassName("android.widget.ScrollView")
    }
}

class ExprBodyClassNameView(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)
    }

    override fun getAccessibilityClassName(): CharSequence = "android.widget.ScrollView"
}

class NullEarlyReturnView(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo?) {
        super.onInitializeAccessibilityNodeInfo(info)
        if (info == null) return
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
    }
}

fun makeLocalView(context: Context): View {
    class LocalClassView(c: Context) : View(c) {
        override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
            super.onInitializeAccessibilityNodeInfo(info)
            info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
            info.setClassName("android.widget.ScrollView")
        }
    }
    return LocalClassView(context)
}

open class CustomScrollBase(context: Context) : ScrollView(context)

class DeepScrollSubclass(context: Context) : CustomScrollBase(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
    }
}

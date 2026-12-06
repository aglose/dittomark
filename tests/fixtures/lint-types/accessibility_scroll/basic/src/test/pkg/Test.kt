package test.pkg

import android.annotation.SuppressLint
import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import android.view.accessibility.AccessibilityNodeInfo.CollectionInfo
import android.widget.ScrollView

class PositiveSetClassNameLiteral(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
    }
}

class PositiveSetClassNameLiteralClass(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)
        info.setClassName(ScrollView::class.java.name)
    }
}

class PositiveCollectionInfoIntConst(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(4096)
        info.setCollectionInfo(CollectionInfo.obtain(1, 1, false))
    }
}

class PositiveGetAccessibilityClassName(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(8192)
    }

    override fun getAccessibilityClassName(): CharSequence {
        return ScrollView::class.java.name
    }
}

class PositiveAccessibilityActionField(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityAction.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.HorizontalScrollView")
    }
}

class PositiveScopeAndLocal(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        val local = info
        local.apply {
            addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
            setCollectionInfo(CollectionInfo.obtain(1, 1, false))
        }
    }
}

class PositiveNullableAndModifiers(context: Context) : View(context) {
    /** KDoc comment */
    public override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo?) {
        super.onInitializeAccessibilityNodeInfo(info)
        info?.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info?.setClassName("android.widget.ScrollView")
    }
}

class SuppressedCase(context: Context) : View(context) {
    @SuppressLint("AccessibilityScrollActions")
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
    }
}

class NegativeExtendsScrollView(context: Context) : ScrollView(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
    }
}

class NegativeHasDirectionalAction(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.addAction(AccessibilityAction.ACTION_SCROLL_DOWN)
        info.setClassName("android.widget.ScrollView")
    }
}

class NegativeNoScrollHint(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
    }
}

class NegativeNullSetters(context: Context) : View(context) {
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setCollectionInfo(null)
        info.setClassName(null)
        info.setClassName("android.widget.TextView")
    }
}

class NegativeEscaped(context: Context) : View(context) {
    private var saved: AccessibilityNodeInfo? = null
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
        saved = info
    }
}

class NegativeEscapedArg(context: Context) : View(context) {
    private fun helper(i: AccessibilityNodeInfo) {}
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
        info.setClassName("android.widget.ScrollView")
        helper(info)
    }
}

fun makeAnonymousView(context: Context): View {
    return object : View(context) {
        override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
            super.onInitializeAccessibilityNodeInfo(info)
            info.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
            info.setClassName("android.widget.ScrollView")
        }
    }
}

package test

import android.annotation.SuppressLint
import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.uiautomator.UiObject2

fun onView(block: AccessibilityNodeInfo.() -> Boolean) {}
fun onViews(block: AccessibilityNodeInfo.() -> Boolean) {}
fun onViewOrNull(block: AccessibilityNodeInfo.() -> Boolean) {}
fun onViewWithFirst(block: AccessibilityNodeInfo.() -> Boolean, extra: Int) {}
fun onView(block: AccessibilityNodeInfo.() -> Boolean, extra: Int) {}
fun onElement(block: AccessibilityNodeInfo.() -> Boolean) {}

class Holder(val text: String) {
    fun text(): String = text
}

class SubNode : AccessibilityNodeInfo()

fun positiveCases(
    node: AccessibilityNodeInfo,
    nullable: AccessibilityNodeInfo?,
    custom: other.AccessibilityNodeInfo,
) {
    onView {
        val a = text
        val b = this.text
        val c = node.text
        val d = nullable?.text
        val e = custom.text
        text == "hello"
    }
    onViews({
        text != null
    })
    onViewOrNull {
        node.text == "world"
    }
    // Nested onView should report once per text access
    onView {
        onView {
            text == "nested"
        }
        true
    }
}

fun negativeCases(
    node: AccessibilityNodeInfo,
    uiObj: UiObject2,
    holder: Holder,
    sub: SubNode,
) {
    // Outside onView/onViews/onViewOrNull
    val outside = node.text
    onElement {
        text == "ok"
    }
    onView {
        // Explicit getText() calls are not flagged by TextPropertyVisitor
        val a = getText()
        val b = node.getText()
        // Non-AccessibilityNodeInfo receivers
        val c = uiObj.text
        val d = holder.text
        val e = holder.text()
        // Subclass simple name != AccessibilityNodeInfo
        val f = sub.text
        // Shadowed local variable
        run {
            val text = "shadowed"
            val g = text
        }
        // Inside inner with(holder) receiver
        with(holder) {
            val h = text
        }
        true
    }
    // Lambda is NOT the last argument
    onView({ text == "ignored" }, 42)
}

@SuppressLint("DontUseAccessibilityNodeInfoGetText")
fun suppressedCase(node: AccessibilityNodeInfo) {
    onView {
        node.text == "suppressed" && text == "suppressed"
    }
}

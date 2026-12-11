package test.pkg

import android.app.Activity
import android.content.Context
import android.os.Build
import android.os.Bundle
import android.view.View
import android.widget.TextView
import androidx.annotation.ChecksSdkIntAtLeast
import androidx.annotation.RequiresApi
import java.util.function.Predicate

fun kotlinMapped(s: String, list: MutableList<String>, map: MutableMap<String, Int>, cs: CharSequence): Int {
    val a = s.isBlank()
    val b = s.repeat(2)
    val c = s.lines()
    val d = map.getOrDefault("a", 1)
    map.forEach { k, v -> println(k + v) }
    list.removeIf { it.isEmpty() }
    val e = list.stream()
    list.sort(null)
    map.putIfAbsent("k", 2)
    map.computeIfAbsent("k") { 3 }
    val g = cs.chars()
    list.forEach { println(it) }
    list.replaceAll { it }
    return d
}

@ChecksSdkIntAtLeast(api = 26)
fun isAtLeastO(): Boolean = Build.VERSION.SDK_INT >= 26

val IS_O: Boolean get() = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O

inline fun ifO(block: () -> Unit) { if (Build.VERSION.SDK_INT >= 26) block() }

fun guards(view: View, flag: Boolean) {
    if (isAtLeastO()) view.setTooltipText("a")
    if (IS_O) view.setTooltipText("b")
    ifO { view.setTooltipText("c") }
    if (flag && Build.VERSION.SDK_INT >= 26) view.setTooltipText("d")
    if (Build.VERSION.SDK_INT >= 26 && flag) view.setTooltipText("e")
    if (Build.VERSION.SDK_INT < 26) { println() } else { view.setTooltipText("f") }
    val x = if (Build.VERSION.SDK_INT >= 26) view.getTooltipText() else null
    when {
        Build.VERSION.SDK_INT >= 26 -> view.setTooltipText("g")
        else -> {}
    }
    val ok = Build.VERSION.SDK_INT >= 26
    if (ok) view.setTooltipText("h")
    if (Build.VERSION.SDK_INT >= 26) {
        listOf(1).forEach { view.setTooltipText("i") }
        val r = Runnable { view.setTooltipText("j") }
        r.run()
    }
    if (Build.VERSION.SDK_INT > 25) view.setTooltipText("k")
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) view.setTooltipText("l")
    Build.VERSION.SDK_INT >= 26 || return
    view.setTooltipText("m")
}

fun earlyReturnWhen(view: View) {
    when {
        Build.VERSION.SDK_INT < 26 -> return
    }
    view.setTooltipText("n")
}

fun elseExit(view: View) {
    if (Build.VERSION.SDK_INT >= 26) {
        println()
    } else {
        return
    }
    view.setTooltipText("o")
}

fun throwExit(view: View) {
    if (Build.VERSION.SDK_INT < 26) throw IllegalStateException()
    view.setTooltipText("p")
}

@RequiresApi(26)
class Api26Holder(val view: View) {
    val tip = view.getTooltipText()
    fun f() { view.setTooltipText("q") }
    inner class Inner { fun g() { view.setTooltipText("r") } }
    companion object { fun h(v: View) { v.setTooltipText("s") } }
}

class Sub(ctx: Context) : TextView(ctx) {
    fun own() {
        setTooltipText("t")                 // unqualified, inherited: reported
    }
    override fun setTooltipText(tooltipText: CharSequence?) {
        super.setTooltipText(tooltipText)   // super call from an override: not reported
    }
}

class Act : Activity() {
    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        val v = requireViewById<View>(1)   // API 28
        if (Build.VERSION.SDK_INT >= 28) { requireViewById<View>(2) }
    }
}

@Suppress("NewApi")
fun suppressedKotlin(view: View) { view.setTooltipText("u") }

@android.annotation.SuppressLint("NewApi")
fun suppressedLint(view: View) { view.setTooltipText("v") }

fun suppressedComment(view: View) {
    //noinspection NewApi
    view.setTooltipText("w")
}

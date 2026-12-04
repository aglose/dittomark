package app.shadow

import android.util.Log as L
import android.util.Log.d as dd

class Outer {
    object String {
        fun format(s: kotlin.String, vararg a: Any) = s
    }
    fun f() = String.format("%d", 1)
}

fun local() {
    class String { companion object { fun format(s: kotlin.String, vararg a: Any) = s } }
    String.format("%d", 2)
}

fun logs() {
    L.d("t", kotlin.String.format("%d", 3))
    dd("t", kotlin.String.format("%d", 4))
    android.util.`Log`.d("t", kotlin.String.format("%d", 5))
    L.`d`("t", kotlin.String.format("%d", 6))
}

object Timber {
    fun d(s: kotlin.String) {}
    fun g() = d(kotlin.String.format("%d", 7))
}

package app.top

import java.util.*

class Locale {
    companion object {
        fun getDefault() = 1
    }
}

val shadowedByPackage = Locale.getDefault()
val fq = java.util.Locale.getDefault()

object String {
    fun format(s: kotlin.String, vararg a: Any) = s
}

fun f() = String.format("%d", 1)
fun g() = kotlin.String.format("%d", 1)

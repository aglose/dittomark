package app.jstat

import java.lang.String.format
import java.lang.String.format as jf
import kotlin.text.format as kf
import kotlin.text.capitalize as cap
import java.util.Locale.getDefault as gd

fun j() {
    format("%d", 1)
    jf("%d", 2)
    kotlin.String.kf("%d", 3)
    "a".cap()
    "b".capitalize()
}

object O {
    val l = gd()
    val l2 = java.util.Locale.`getDefault`()
}

class Shadow {
    fun format(s: kotlin.String, vararg a: Any) = s
    fun g() = format("%d", 4)
}

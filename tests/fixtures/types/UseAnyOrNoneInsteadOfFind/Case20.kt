package c20

import kotlin.collections.find as lookup

fun f(l: List<Int>) {
    val a = l.lookup { it > 1 } != null
    val b = l.firstOrNull { it > 1 } != null
}

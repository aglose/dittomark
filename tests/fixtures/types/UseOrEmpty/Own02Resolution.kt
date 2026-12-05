package o2

import kotlin.collections.emptyList as noItems

fun emptySet(): Set<Int> = setOf(1)

class Shadow {
    fun emptyList(): List<Int> = listOf(1)
    fun f(x: List<Int>?) = x ?: emptyList()
    fun g(x: Set<Int>?) = x ?: emptySet()
    fun h(x: Map<String, Int>?) = x ?: emptyMap()
    inner class Inner {
        fun k(x: List<Int>?) = x ?: emptyList()
    }
}

class Plain {
    fun f(x: List<Int>?) = x ?: emptyList()
}

fun local(x: List<Int>?): List<Int> {
    fun emptyList() = listOf(2)
    return x ?: emptyList()
}

fun alias(x: List<Int>?) = x ?: noItems()
fun lambda(x: List<Int>?, emptyList: () -> List<Int>) = x ?: emptyList()
fun viaVariable(x: List<Int>?) {
    val emptyList = { listOf(1) }
    val y = x ?: emptyList()
}

fun withTypeArgs(x: List<Int>?, y: Map<String, Int>?, z: Set<String>?, w: Sequence<Int>?, v: Array<String>?) {
    val a = x ?: emptyList<Int>()
    val b = y ?: emptyMap<String, Int>()
    val c = z ?: emptySet<String>()
    val d = w ?: emptySequence<Int>()
    val e = v ?: emptyArray<String>()
    val f = x ?: listOf<Int>()
    val g = y ?: mapOf<String, Int>()
    val h = z ?: setOf<String>()
    val i = w ?: sequenceOf<Int>()
    val j = v ?: arrayOf<String>()
    val k = y ?: mapOf("a" to 1)
    val l = z ?: setOf("a")
    val m = w ?: sequenceOf(1)
    val n = v ?: arrayOf("a")
}

@Suppress("UseOrEmpty")
fun suppressed(x: List<Int>?) = x ?: emptyList()

fun suppressedInside(x: List<Int>?): List<Int> {
    @Suppress("UseOrEmpty")
    val a = x ?: emptyList()
    return a
}

package o1

import java.util.ArrayList as JArrayList

typealias Names = List<String>
typealias MaybeNames = List<String>?

class Box<T>(val items: List<T>?, val tagged: Map<String, T>?) {
    fun a() = items ?: emptyList()
    fun b() = tagged ?: emptyMap()
    fun c() = this.items ?: emptyList()
}

fun <T : List<Int>> bounded(x: T?) = x ?: emptyList()
fun <T> unbounded(x: T?) = x ?: emptyList<Int>()

fun test(
    a: ArrayList<Int>?,
    b: Collection<Int>?,
    c: Iterable<Int>?,
    d: Any?,
    e: MutableSet<Int>?,
    f: HashMap<String, Int>?,
    g: LinkedHashMap<String, Int>?,
    h: MutableMap<String, Int>?,
    i: Names?,
    j: MaybeNames,
    k: Set<Int>?,
    l: Map<Int, Int>?,
    m: Sequence<Int>?,
    n: Array<String>?,
    o: IntArray?,
    p: String?,
    q: CharSequence?,
    r: StringBuilder?,
    s: Array<out Int>?,
    t: JArrayList<Int>?,
    u: List<Int>?,
    v: List<Int>??,
) {
    val a1 = a ?: emptyList()
    val a2 = a ?: emptySet()
    val b1 = b ?: emptyList()
    val b2 = b ?: emptySet()
    val c1 = c ?: emptyList()
    val d1 = d ?: emptyList<Int>()
    val e1 = e ?: emptySet()
    val e2 = e ?: emptyList()
    val f1 = f ?: emptyMap()
    val g1 = g ?: emptyMap()
    val h1 = h ?: emptyMap()
    val i1 = i ?: emptyList()
    val j1 = j ?: emptyList()
    val k1 = k ?: emptySet()
    val k2 = k ?: setOf()
    val l1 = l ?: emptyMap()
    val l2 = l ?: mapOf()
    val m1 = m ?: emptySequence()
    val m2 = m ?: sequenceOf()
    val n1 = n ?: emptyArray()
    val n2 = n ?: arrayOf()
    val o1 = o ?: IntArray(0)
    val p1 = p ?: ""
    val p2 = p ?: """"""
    val p3 = p ?: "a"
    val p4 = p ?: "${'$'}p"
    val q1 = q ?: ""
    val r1 = r ?: ""
    val s1 = s ?: emptyArray()
    val t1 = t ?: emptyList()
    val u1 = u ?: emptyList<Int>()
    val u2 = u ?: listOf<Int>()
    val u3 = u ?: listOf(1)
    val u4 = u ?: listOf(*arrayOf<Int>())
    val u5 = u ?: (emptyList())
    val u6 = u ?: kotlin.collections.emptyList()
    val u7 = u ?: emptyList<Int>().also { }
    val u8 = u ?: mutableListOf()
    val u9 = u ?: arrayListOf()
    val u10 = u ?:
        emptyList()
    val u11: Collection<Int> = u ?: emptyList()
    val u12: Any = u ?: emptyList<Int>()
}

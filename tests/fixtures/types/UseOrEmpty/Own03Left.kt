package o3

import java.util.HashMap as JHashMap

class Holder(val items: List<Int>?, var mutable: List<Int>?, val inner: Holder?) {
    val own: List<Int>? = null
    fun call(): List<Int>? = null
    fun prop() = items ?: emptyList()
    fun mut() = mutable ?: emptyList()
    fun own() = own ?: emptyList()
    fun call2() = call() ?: emptyList()
    fun call3() = this.call() ?: emptyList()
    fun chain() = inner?.items ?: emptyList()
    fun chain2() = inner?.inner?.call() ?: emptyList()
    fun chain3() = inner!!.items ?: emptyList()
    fun bang() = items!! ?: emptyList()
    fun parenthesized() = (items) ?: emptyList()
    fun parenthesized2() = (inner?.items) ?: emptyList()
}

fun top(h: Holder, hn: Holder?) {
    val a = h.items ?: emptyList()
    val b = hn?.items ?: emptyList()
    val c = h.call() ?: emptyList()
    val d = hn?.call() ?: emptyList()
    val e = h.inner?.items ?: emptyList()
}

fun smart(x: List<Int>?, y: List<Int>?, z: List<Int>?, h: Holder) {
    if (x != null) {
        val a = x ?: emptyList()
    }
    if (y == null) {
        return
    }
    val b = y ?: emptyList()
    val c = z ?: emptyList()
    if (z is List<Int>) {
        val d = z ?: emptyList()
    }
    if (h.items != null) {
        val e = h.items ?: emptyList()
    }
}

fun elsewhere(x: List<Int>?, y: List<Int>?) {
    val a = x ?: emptyList()
    if (y != null) println(y.size)
}

fun javaMaps(m: Map<String, List<Int>>, mm: MutableMap<String, List<Int>>, jm: JHashMap<String, List<Int>>, hm: HashMap<String, List<Int>>, k: String) {
    val a = m[k] ?: emptyList()
    val b = mm[k] ?: emptyList()
    val c = jm[k] ?: emptyList()
    val d = hm[k] ?: emptyList()
    val e = m.get(k) ?: emptyList()
    val f = (m[k]) ?: emptyList()
    val g = m[k] ?: emptySet()
    val h = m["a"] ?: emptyList()
}

fun lists(l: List<List<Int>?>, a: Array<List<Int>?>, ml: MutableList<List<Int>?>) {
    val x = l[0] ?: emptyList()
    val y = a[0] ?: emptyList()
    val z = ml[0] ?: emptyList()
    val w = l.get(0) ?: emptyList()
}

class Own {
    operator fun get(i: Int): List<Int>? = null
    operator fun get(s: String): Set<Int>? = null
    operator fun <T> get(c: Class<T>): List<T>? = null
}

fun own(o: Own) {
    val a = o[1] ?: emptyList()
    val b = o["a"] ?: emptySet()
    val c = o["a"] ?: emptyList()
    val d = o[String::class.java] ?: emptyList()
}

fun java() {
    val a = System.getenv("X") ?: ""
    val b = System.getProperty("x") ?: ""
    val c = System.getenv()["x"] ?: ""
    val d = java.util.Collections.emptyList<Int>() ?: emptyList()
    val e = Thread.currentThread().name ?: ""
    val f = java.io.File("x").list() ?: emptyArray()
    val g = java.io.File("x").name ?: ""
    val h = java.io.File("x").parent ?: ""
    val i = java.io.File("x").listFiles() ?: emptyArray()
}

fun nested(x: List<Int>?, y: List<Int>?) {
    val a = x ?: y ?: emptyList()
    val b = (x ?: y) ?: emptyList()
    val c = x ?: emptyList() ?: emptyList()
    val d = x?.let { it } ?: emptyList()
    val e = x?.filter { it > 0 } ?: emptyList()
    val f = x?.map { it + 1 } ?: emptyList()
    val g = x.takeIf { it?.isNotEmpty() == true } ?: emptyList()
    val h = if (x == null) y else x
    val i = h ?: emptyList()
    val j = (if (x == null) y else x) ?: emptyList()
    val k = when { x != null -> x; else -> y } ?: emptyList()
}

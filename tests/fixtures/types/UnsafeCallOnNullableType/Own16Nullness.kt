package p14

fun use(a: Any?) {}
fun foo(): String? = null
fun bar(): Int = 1
fun cond(): Boolean = true

class Q(val price: Double, val name: String?)
class O2(val w: String)

fun a1(q: Q?) {
    val p = q?.price
    p!!
}

fun a2(q: Q?) {
    val p = q?.price
    p?.let { use(it) }
    p ?: bar()
    if (q != null) p!!
}

fun a3(q: Q?) {
    val p = q?.price
    if (p != null) {
        q!!
        q?.price
        p!!
        p?.toInt()
    }
}

fun a4(o: O2, n: O2?) {
    o?.w!!
    (o?.w)?.length
    o?.w ?: bar()
    if (n != null) {
        n?.w!!
        n?.w ?: bar()
        val z = n?.w
        z!!
    }
    n?.w!!
}

class C {
    val a = foo()
    val b = "x"
    val d = listOf(1)
    val e = foo() ?: "y"
    val g = if (cond()) null else 1
    val h = d.firstOrNull()
    val i = b.length
    var j = foo()
    val k get() = foo()
    val m by lazy { foo() }

    fun f() {
        a!!
        b!!
        d!!
        e!!
        g!!
        h!!
        i!!
        j!!
        k!!
        m!!
    }

    companion object {
        val ca = foo()
        val cb = "x"
    }
}

val ta = foo()
val tb = "x"
val tc = listOf(foo())
val td = mapOf("a" to 1)

fun b1(c: C) {
    c.a!!
    c.b!!
    c.d!!
    c.e!!
    c.g!!
    c.h!!
    c.i!!
    c.j!!
    c.k!!
    c.m!!
    C.ca!!
    C.cb!!
    ta!!
    tb!!
    tc!!
    tc[0]!!
    td["a"]!!
    c.b?.length
    c.e?.length
    tb?.length
    c.a?.length
}

fun h1() = foo()
fun h2() = "a"
fun h3() = if (cond()) null else 1
fun h4() = h1()
fun h5() = h2()
fun h6(n: Int): Int? = if (n > 0) h6(n - 1) else null
fun h7() = listOf("a")

fun b2() {
    h1()!!
    h2()!!
    h3()!!
    h4()!!
    h5()!!
    h6(1)!!
    h7()!!
    h7()[0]!!
    h2()?.length
    h5()?.length
    h1()?.length
    h2() ?: bar()
}

fun b3(x: String?, y: String) {
    listOf("a").first()!!
    mapOf("a" to 1)["a"]!!
    listOf(x).first()!!
    val l = listOf(foo())
    l[0]!!
    arrayOf("a")[0]!!
    x.let { it }!!
    run { foo() }!!
    foo().also { }!!
    "a".also { }!!
    foo()?.let { it.length }!!
    "a".let { it.length }!!
    with("a") { length }!!
    x?.takeIf { true }!!
    "a".takeIf { true }!!
    y.let { it }!!
    y.run { this }!!
    y.apply { }!!
    listOf(y).map { it }!!
    listOf(y).map { it }[0]!!
    listOf(y).firstOrNull()!!
    listOf(y).first { true }!!
    y.also { }?.length
    y.let { it }?.length
    y.trim()?.length
    y.trim() ?: bar()
    y.let { it } ?: bar()
    y.also { } ?: bar()
}

fun b4(x: Any?, n: Int, s: String) {
    (1 + 2)!!
    ("a" + x)!!
    (n == 1)!!
    (x as String)!!
    (x as? String)!!
    (x is String)!!
    "$x"!!
    { 1 }!!
    object {}!!
    ::foo!!
    String::class!!
    (-n)!!
    (!cond())!!
    (n..3)!!
    (n in 1..3)!!
    (s[0])!!
    (n + 1L)!!
    (s + s)?.length
    (n * 2)?.toString()
    (n until 3)!!
    (s to n)!!
    (n shl 1)!!
    1!!
    1.5!!
    'c'!!
    true!!
    null!!
}

operator fun Q.plus(o: Q): Q? = null
operator fun Q.unaryMinus(): Q? = null
operator fun Q.not(): Q? = null
operator fun Q.get(i: Int): String? = null
operator fun Q.rangeTo(o: Q): Q? = null
infix fun Q.with(o: Q): Q? = null
operator fun Q.contains(o: Int): Boolean = true
operator fun Q.compareTo(o: Q): Int = 0

fun b5(q: Q) {
    (q + q)!!
    (-q)!!
    (!q)!!
    q[0]!!
    (q..q)!!
    (q with q)!!
    (1 in q)!!
    (q < q)!!
    (q == q)!!
    (q === q)!!
}

fun b6(x: String?) {
    val t = try { foo() } catch (e: Exception) { "a" }
    t!!
    val u = try { "b" } catch (e: Exception) { "a" }
    u!!
    val v = when { cond() -> "a"; else -> "b" }
    v!!
    val w = when { cond() -> "a"; else -> null }
    w!!
    val y = if (cond()) x else "a"
    y!!
    val z = if (x != null) x else "a"
    z!!
    val k = x ?: foo()
    k!!
    val m = x ?: foo() ?: "c"
    m!!
    val n = (x)
    n!!
    val o = x!!
    o!!
    x?.length
}

fun b7(l: List<String>, m: Map<String, Int>, a: Array<String?>, ia: IntArray) {
    for (e in l) e!!
    for (e in a) e!!
    for (e in ia) e!!
    for ((k, v) in m) {
        k!!
        v!!
    }
    for (i in 0..3) i!!
    for (i in l.indices) i!!
    for ((i, e) in l.withIndex()) {
        i!!
        e!!
    }
    for (c in "abc") c!!
    l.forEach { it!! }
    l.forEachIndexed { i, e ->
        i!!
        e!!
    }
    m.forEach { (k, v) ->
        k!!
        v!!
    }
    m.forEach { e -> e.value!! }
    l.map { it.length }.forEach { it!! }
    l.firstOrNull()?.let { it!! }
    l.mapNotNull { foo() }.forEach { it!! }
    a.filterNotNull().forEach { it!! }
    a.forEach { it!! }
}

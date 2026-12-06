package p15

fun use(a: Any?) {}
fun foo(): String? = null
fun bar(): Int = 1
fun cond(): Boolean = true
fun <T> id(t: T): T = t
fun <T> idn(t: T): T? = t
fun <T : Any> nn(t: T?): T = t!!
fun <T> pick(a: T, b: T): T = a
fun <T> first(l: List<T>): T = l[0]
fun <K, V> value(m: Map<K, V>): V = m.values.first()

fun g1(x: String?, y: String) {
    listOf("a", foo())[0]!!
    listOf(foo(), "a")[0]!!
    listOf("a", "b")[0]!!
    listOf(y, x)[0]!!
    listOf(y, y).first()!!
    listOf(y, x).first()!!
    listOf(y, null).first()!!
    setOf(1, null).first()!!
    listOfNotNull(foo())[0]!!
    listOfNotNull(foo()).first()!!
    arrayOf(foo(), "a")[0]!!
    mutableListOf<String?>()[0]!!
    emptyList<String>()[0]!!
    listOf<String?>("a")[0]!!
    listOf<String?>("a").first()!!
    mutableListOf("a").first()!!
    mutableListOf(foo()).first()!!
    Pair("a", foo()).second!!
    Pair(foo(), "a").first!!
    Pair("a", foo()).first!!
    Triple(1, foo(), "a").third!!
    ("a" to foo()).second!!
    maxOf(1, 2)!!
    minOf(y, y)!!
    id(y)!!
    id(x)!!
    id(foo())!!
    idn(y)!!
    nn(x)!!
    pick(y, x)!!
    pick(x, y)!!
    pick(y, y)!!
    pick(y, null)!!
    first(listOf(y))!!
    first(listOf(x))!!
    value(mapOf(y to x))!!
    value(mapOf(x to y))!!
    id(id(y))!!
    id(listOf(x)).first()!!
    id(y)?.length
    pick(y, y)?.length
    pick(y, x)?.length
    id(y) ?: bar()
    listOf(y).first() ?: bar()
    listOf(y, x).first() ?: bar()
}

fun g2(x: String?, y: String) {
    x.let { it }!!
    y.let { it }!!
    y.let { foo() }!!
    y.let { 1 }!!
    y.let { }!!
    y.let { if (cond()) return@let null; "a" }!!
    y.let { if (cond()) "b" else null }!!
    y.let { val z = 1 }!!
    y.let { use(it) }!!
    y.let { var z = 1; z = 2 }!!
    y.let { it.length }?.toString()
    y.run { length }!!
    y.run { foo() }!!
    x?.run { length }!!
    run { y }!!
    run { x }!!
    run { }!!
    with(y) { length }!!
    with(y) { foo() }!!
    with(x) { this }!!
    y.let { a -> a }!!
    y.let { a -> x }!!
    y.let { it }.let { it }!!
    x?.let { it } ?: bar()
    y.let { it } ?: bar()
    y.let { x } ?: bar()
    y.let { return }!!
    use(1)
}

fun g3(x: String?, y: String) {
    if (x != null) {
        id(x)!!
        listOf(x).first()!!
        listOf(x)[0]!!
        pick(x, y)!!
        x.let { it }!!
        run { x }!!
        id(x)?.length
    }
    val a = id(x)
    a!!
    val b = id(y)
    b!!
    val c = listOf(x)
    c[0]!!
    val d = listOf(y)
    d[0]!!
    d.first()!!
    val e = if (x != null) listOf(x) else listOf(y)
    e[0]!!
    val f = if (x != null) id(x) else y
    f!!
    val g = x?.let { listOf(it) }
    g!!
    g?.first()!!
    val h = y.let { listOf(it) }
    h[0]!!
}

class Box<T>(val v: T, val n: T?) {
    fun get(): T = v
    fun getN(): T? = n
    fun <R> map(f: (T) -> R): R = f(v)
}

fun g4(b: Box<String>, c: Box<String?>, x: String?) {
    b.v!!
    b.n!!
    c.v!!
    c.n!!
    b.get()!!
    b.getN()!!
    c.get()!!
    c.getN()!!
    b.v?.length
    b.get()?.length
    c.v?.length
    Box("a", null).v!!
    Box(x, null).v!!
    Box("a", null).get()!!
    Box(x, null).get()!!
    Box(foo(), null).get()!!
    val d = Box(x, x)
    d.v!!
    d.get()!!
    if (x != null) {
        val e = Box(x, x)
        e.v!!
        e.get()!!
        Box(x, null).v!!
    }
    b.map { it.length }!!
    b.map { foo() }!!
}

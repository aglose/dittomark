package p10

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true
fun bar(): Int = 1
fun never(): Nothing = throw IllegalStateException()

fun t1() {
    var v: String? = foo()
    v = "a"
    try { v = foo() } catch (e: Exception) { v!! }
}

fun t2() {
    var v: String? = foo()
    try { v = "a" } catch (e: Exception) { v!! }
}

fun t3() {
    var v: String? = foo()
    try { v = "a" } finally { v!! }
}

fun t4() {
    var v: String? = foo()
    try { v = "a" } finally { }
    v!!
}

fun t5() {
    var v: String? = foo()
    try { v = "a" } catch (e: Exception) { }
    v!!
}

fun t6() {
    var v: String? = foo()
    try { bar() } catch (e: Exception) { v = "a" }
    v!!
}

fun t7() {
    var v: String? = foo()
    try { bar() } finally { v = "a" }
    v!!
}

fun t8(x: String?) {
    try { bar() } finally { x!! }
    x!!
}

fun t9(x: String?) {
    try { x!! } catch (e: Exception) { bar() }
    x!!
}

fun t10(x: String?) {
    try { bar() } catch (e: Exception) { return } finally { x!! }
    x!!
}

fun t11(x: String?) {
    try { x!! } catch (e: Exception) { x!! }
    x!!
}

fun t12(x: String?) {
    try { x!! } catch (e: Exception) { x!! } finally { bar() }
    x!!
}

fun t13(x: String?) {
    val v = try { x!! } catch (e: Exception) { "" }
    x!!
}

fun t14(x: String?) {
    try { if (x == null) return } finally { bar() }
    x!!
}

fun t15(x: String?) {
    try { return } catch (e: Exception) { x!! }
    x!!
}

fun t16() {
    var v: String? = foo()
    v = "a"
    try { bar() } catch (e: Exception) { v = foo() } finally { v!! }
}

fun t17() {
    var v: String? = foo()
    v = "a"
    try { v = foo() } finally { bar() }
    v!!
}

fun t18() {
    var v: String? = foo()
    v = "a"
    try { bar() } catch (e: Exception) { v = foo() }
    v!!
}

fun t19(x: String?) {
    try { bar() } catch (e: Exception) { x!! } catch (e: Error) { x!! }
    x!!
}

fun t20(x: String?) {
    try { x!! } catch (e: Exception) { return }
    finally { x!! }
}

inline fun inl(f: () -> Unit) { f() }
inline fun inlCross(crossinline f: () -> Unit) { f() }
inline fun inlNo(noinline f: () -> Unit) { f() }
fun plain(f: () -> Unit) { f() }
inline fun <T> inlT(x: T) {}

fun l1(l: List<Int>) {
    var v: String? = foo()
    l.forEach { v = null }
    if (v != null) v!!
}

fun l2() {
    var v: String? = foo()
    inl { v = null }
    if (v != null) v!!
}

fun l3() {
    var v: String? = foo()
    inlCross { v = null }
    if (v != null) v!!
}

fun l4() {
    var v: String? = foo()
    inlNo { v = null }
    if (v != null) v!!
}

fun l5() {
    var v: String? = foo()
    plain { v = null }
    if (v != null) v!!
}

fun l6() {
    var v: String? = foo()
    repeat(2) { v = null }
    if (v != null) v!!
}

fun l7(l: List<Int>) {
    var v: String? = foo()
    if (v != null) {
        l.forEach { v!! }
        v = null
    }
}

fun l8() {
    var v: String? = foo()
    if (v != null) {
        plain { v!! }
        v = null
    }
}

fun l9(l: List<Int>) {
    var v: String? = foo()
    if (v != null) {
        l.forEach {
            v!!
            v = foo()
        }
        v!!
    }
}

fun l10(l: List<Int>) {
    var v: String? = foo()
    v = "a"
    l.forEach { use(it) }
    v!!
    l.map { v = foo(); it }
    v!!
}

fun l11() {
    var v: String? = foo()
    inlT({ v = null })
    if (v != null) v!!
}

fun l12(l: List<Int>) {
    var v: String? = foo()
    val r = Runnable { v = null }
    if (v != null) v!!
    use(r)
}

fun l13(x: String?) {
    val s = x?.let { it!! }
    val t = x.let { it!! }
    x?.also { it!! }
    x?.run { this!! }
    x?.apply { this!! }
    with(x) { this!! }
}

fun l14(x: String?) {
    x?.let { y -> y!! }
    listOf(x).forEach { it!! }
    listOf("a").forEach { it!! }
}

fun k1() {
    class L {
        fun m() {
            return
            bar()
        }
        val p = 5
        init {
            never()
        }
        val q = 5
        val r: Int get() = 5
        fun n() {
            bar()
        }
    }
    bar()
}

fun k2(x: String?) {
    class L {
        fun m() { x!! }
        init { x!! }
        fun n() { x!! }
    }
    val o = object {
        fun m() { x!! }
        init { x!! }
        fun n() { x!! }
    }
    use(o)
}

fun k3() {
    val o = object {
        fun m() {
            bar()
        }
        init {
            never()
        }
        val q = 5
        fun n() {
            bar()
        }
    }
    use(o)
}

fun k4(): Int {
    class L(val a: Int = return 1) {
        constructor() : this(1) {
            return
            bar()
        }
    }
    return 2
}

fun m1(x: String?) {
    if (x != null) {
        if (x == null) {
            x!!
            bar()
        }
    }
}

fun m2(x: String?) {
    var y: Any? = null
    y = x
    if (x != null) y!!
    if (y is String) use(x.length)
}

fun m3(x: Any?) {
    if (x is String) {
        val y = x
        y!!
        x!!
        use(y.length)
    }
}

fun m4(x: String?, y: String?) {
    val z: String? = x
    if (z != null) x!!
    val w = y as? String
    if (w != null) y!!
}

fun m5(x: String?): Int {
    x ?: return 1
    val y = if (cond()) x else "a"
    y!!
    val z = if (cond()) x else null
    z!!
    return 2
}

fun m6(a: Int?, b: Int) {
    val c = a ?: b
    c!!
    val d = a ?: 3
    d!!
    val e = a?.plus(1) ?: 0
    e!!
    val f = (a ?: 0) + 1
    f!!
    val g = a?.toString()
    g!!
    val h = a.toString()
    h!!
}

fun <T : Any> m7(t: T, u: T?, l: List<T>, m: List<T?>) {
    t?.toString()
    u?.toString()
    l[0]!!
    m[0]!!
    t ?: bar()
    u ?: bar()
}

fun <T> m8(t: T, u: T?, l: List<T>) {
    t?.toString()
    u?.toString()
    l[0]!!
    t ?: bar()
    if (t != null) t!!
    if (u != null) u!!
}

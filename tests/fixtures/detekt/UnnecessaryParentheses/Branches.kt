package parens

annotation class Ann(val v: IntArray = [])
interface I
open class B(x: Int)

fun foo(vararg x: Any?, y: Any? = null): Any? = x

fun basics(a: Int, b: Int, c: Boolean, s: String?, l: List<Int>) {
    var x = 0
    val v1 = (a)
    val v2 = ((a))
    val v3 = (a + b) * a
    val v4 = a * (b + a)
    val v5 = (a * b) + a
    val v6 = a + (b * a)
    val v7 = a - (b - a)
    val v8 = (a - b) - a
    val v9 = c && (c && c)
    val v10 = c || (c || c)
    val v11 = (c && c) || c
    val v12 = c && (c || c)
    val v13 = (a).toString()
    val v14 = (a + b).toString()
    val v15 = (-a).toString()
    val v16 = -(a)
    val v17 = -(-a)
    val v18 = -(+a)
    val v19 = +(+a)
    val v19a = +(++x)
    val v19b = -(--x)
    val v19c = -(++x)
    val v19d = !(!c)
    val v19e = ++(x)
    val v19f = (x)++
    val v20 = !(c)
    val v21 = !(c && c)
    val v22 = (s)!!
    val v22a = (s ?: "x")!!
    val v23 = (s ?: "")
    val v24 = s ?: ("x")
    val v25 = s ?: (a + b)
    val v26 = s ?: (s ?: "x")
    val v27 = (s ?: "x") ?: "y"
    val v28 = (a as Int) < b
    val v29 = (a as Int) > b
    val v29a = b < (a as Int)
    val v30 = (a) as Int
    val v31 = (a) is Int
    val v32 = (a in l) is Boolean
    val v33 = a in (l)
    val v33a = (a is Int) in listOf(true)
    val v34 = (a to b) to c
    val v35 = a to (b to c)
    val v36 = (a..b)
    val v37 = (a)..(b)
    val v38 = l[(a)]
    val v39 = (l)[a]
    val v40 = (l + l)[a]
    val v41 = (::basics)
    val v42 = (l)::size
    val v43 = (a + b)::class
    val v43a = (a)::class
    val v44 = "${(a)} ${(a + b)}"
    val v45 = listOf((a), (a + b), (if (c) a else b), (c && c))
    val v46 = foo(y = (a))
    val v47 = (a.dec()).inc()
    val v48 = (s?.length)?.inc()
    val v49 = (s?.length).toString()
    val v50 = (s!!).length
    val v51 = (a as Number).toInt()
    val v52 = (a is Number).not()
    val v53 = (s ?: "x").length
    val v54 = (object : Any() {}).toString()
    val v55 = (((a)))
    val v56 = ( /* comment */ a )
    val v57 = (l@ a)
    val v58 = (@Suppress("x") a)
    val v59 = l@ (a + b)
    val v60 = (a shl b) shl a
    val v61 = a shl (b shl a)
    val v62 = a shl (b)
    val v63 = (a shl b) + a
    val v64 = (a + b) shl a
    val v65 = 1..(.5)
    val v66 = (.5)..1.0
    val v67 = (a == b) == c
    val v68 = c == (a == b)
    val v69 = (a < b) == c
    val v70 = (a == b) < c
    x = (a)
    x += (a + b)
    x = (a + b) * 2
    (x) = a
    foo { (a) }
    foo((a), (a))
    foo(*(arrayOf(1)))
}

fun ifs(a: Int, b: Int, c: Boolean): Int {
    val i1 = (if (c) a else b)
    val i2 = (if (c) a else b) + 1
    val i3 = 1 + (if (c) a else b)
    val i4 = (if (c) a else b).toString()
    foo((if (c) a else b))
    foo((if (c) a else b), 1)
    foo((if (c) a else b) + 1)
    foo(1 + (if (c) a else b))
    foo(1 + (if (c) a else b), 2)
    val i5 = ((if (c) a else b))
    val i6 = if (c) (if (c) a else b) else b
    val i7 = if (c) a else (if (c) a else b)
    val i8 = listOf(1).map { (if (c) a else b) }
    val i9 = (if (c) a else b) as Int
    val i10 = (if (c) a else null) ?: 3
    val i11 = null ?: (if (c) a else b)
    val i12 = "${(if (c) a else b)}"
    val i13 = listOf(1)[(if (c) 0 else 1)]
    val i14 = (if (c) a else b)::class
    val i15 = -(if (c) a else b)
    val i16 = (if (c) a else b) to 1
    when {
        c -> (if (c) a else b)
        (if (c) true else false) -> 1
    }
    for (i in (if (c) 1..2 else 3..4)) {}
    while ((if (c) true else false)) {}
    if ((if (c) true else false)) return 1
    if (c) return (if (c) a else b) else return 2
    return (if (c) a else b)
}

fun lambdas(a: Int, c: Boolean) {
    val l1 = ({ a })
    val l2 = ({ a })()
    foo()
    ({ a })
    val y1 = a
    ({ a })
    val y2 = a // a comment (with parentheses)
    ({ a })
    val y3 = a /* (c) */
    ({ a })
    val y4 = a // a comment without
    ({ a })
    val y5 = foo(); ({ a })
    foo { a }
    ({ a })
    if (c) { foo() }
    ({ a })
    if (c) { a }
    ({ a })
    class Local { fun f() = foo() }
    ({ a })
    class Local2 { val f = 1 }
    ({ a })
    var z = 1
    z = a
    ({ a })
    z = foo(a) as Int
    ({ a })
    foo(({ a }))
    foo(y = ({ a }))
    foo(a, ({ a }))
    val l3 = @Suppress("x") ({ a })
    val l4 = @Ann ({ a })
    val l5 = lbl@ ({ a })
    val l6 = a to ({ a })
    val l7 = foo() ?: ({ a })
    val l8 = if (c) ({ a }) else ({ a })
}

fun callees(a: Any, l: List<() -> Unit>, f: () -> (() -> Unit)) {
    (foo)()
    (a.toString)()
    (a.toString())()
    (f()) { }
    (f())()
    (this)()
    (l[0])()
    ("s")()
    (1)()
    (null)()
    (a ?: a)()
    (a?.hashCode)()
    ({ a })()
    (::foo)()
    (a as () -> Unit)()
    (f)().invoke()
    a.run { (f)() }
    (l.first())()
    (l.first)()
    (a.b.c)()
    (a.b.c())()
    (a.b[0])()
    (if (true) f else f)()
    (f()()) { }
}

fun arguments(a: Int, b: Int, c: Int, d: Int) {
    foo((a < b), c > d)
    foo((a < b), c)
    foo((a < b), y = c > d)
    foo((a > b), c > d)
    foo(c, (a < b), (c > d))
    foo((a < b), c >= d)
    foo((a <= b), c > d)
    foo((a < b))
    foo((a < b), c, c > d)
}

fun returns(a: Int?, b: Int, c: Boolean): Int {
    val r1 = b + (a ?: return 1)
    val r2 = (a ?: return 1) + b
    val r3 = (a ?: return 1)
    val r4 = (b + (return 2))
    val t1 = (throw IllegalStateException())
    val t2 = a ?: (throw IllegalStateException())
    val t3 = b + (throw IllegalStateException())
    foo((throw IllegalStateException()))
    if (c) return (lbl@ b)
    if (c) return (@Suppress("x") b)
    if (c) return (b + 1)
    if (c) throw (IllegalStateException())
    var f: () -> Unit
    f = (fun() {})
    val g = (fun() {})
    foo((fun() {}))
    val h = (fun(): Int = 1)()
    return (b)
}

fun broken(a: Int, b: Int, c: Boolean, s: String?, l: List<Int>): Int {
    val k1 = (a
        + b)
    val k2 = (a +
        b)
    foo((a
        + b))
    if ((c
        && c)) {}
    val k3 = (a + (b
        * a))
    val k4 = (a + b
        * a)
    val k5 = (s
        ?: "x")
    fun d(x: Int = (a
        + b)) {}
    val k6 = "${(a
        + b)}"
    val k7 = l[(a
        + b)]
    for (i in (a
        ..b)) {}
    val k8 = (a /* c
        */ + b)
    val k9 = (a // c
        + b)
    val k10 = (c
        && c)
    val k11 = (a
        as Int)
    val k12 = (a
        * b + a)
    val k13 = (a * b
        + a) - 1
    val k14 = if (c) (a
        + b) else b
    while (c) (a
        + b)
    val k15 = (
        a + b
    )
    val k16 = (a
        to b)
    val k17 = (a
        in l)
    return (a
        + b)
}

fun whens(a: Int, c: Boolean) {
    when ((a)) {
        (1) -> (a)
        in (1..2) -> a
        else -> (a + 1)
    }
    val w1 = (when (a) { else -> 1 })
    val w2 = (when (a) { else -> 1 }).toString()
    val w3 = (when (a) { else -> 1 }) + 1
    val w4 = (try { a } catch (e: Exception) { 1 })
    val w5 = (try { a } finally { }) + 1
    when {
        (c) -> 1
        (c && c) -> 2
    }
}

class D(x: I) : I by (x)
class E(x: I) : I by ((x))
class S : B((1)) {
    constructor(y: Int) : this()
    val p by (lazy { 1 })
    val g get() = (1)
    var h = 1
        set(value) { field = (value) }
    fun f() = (1)
    fun d(x: Int = (1), y: Int = (x + 1)) = x
    val (d1, d2) = (Pair(1, 2))
    @Ann([(1), (2 + 3)]) val ann = 1
    @Ann(v = (intArrayOf(1))) val ann2 = 1
    init {
        (println())
        (h) = 2
    }
}

enum class En(val x: Int) { A((1)), B((1 + 2)) }

@Suppress("UnnecessaryParentheses")
fun suppressed(a: Int) = (a)

fun partially(a: Int): Int {
    @Suppress("UnnecessaryParentheses")
    val x = (a)
    return (x)
}

val multiline = (
    1
        + 2
    )

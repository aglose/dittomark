// Adversarial cases: the construct in every position, odd trees, odd layouts.
@file:Suppress("unused")

package adversarial

annotation class Ann(val v: Int = 0)

class Positions(val a: Boolean, val b: Boolean) {
    val p1 = if (a) { 1 } else 2
    val p2 by lazy { if (a) { 1 } else 2 }
    val p3: Int
        get() = if (a) { 1 } else 2
    var p4: Int = 0
        set(value) {
            field = if (a) { value } else 0
        }
    val p5: Int get() { return if (a) 1 else { 2 } }

    init {
        if (a) { println() } else println()
        if (a)
            println()
    }

    constructor(x: Int) : this(if (x > 0) { true } else false, false)

    fun defaults(x: Int = if (a) { 1 } else 2, y: Int = if (b)
        1
    else
        2) = if (a) { x } else y

    fun template() = "a ${if (a) { "x" } else "y"} b ${if (b) "x" else "y"}"

    fun rawTemplate() = """
        ${if (a) { "x" } else "y"}
        ${if (a) {
            "x"
        } else "y"}
    """

    companion object {
        val c = if (System.currentTimeMillis() > 0) { 1 } else 2
        fun g(a: Boolean) = if (a) { 1 } else { 2 }
    }

    object Nested {
        fun h(a: Boolean) { if (a) { println() } }
    }

    enum class E(val n: Int) {
        A(if (true) { 1 } else 2) {
            override fun f(a: Boolean) = if (a) { 1 } else 2
        },
        B(2);

        open fun f(a: Boolean): Int = if (a) 1 else { 2 }
    }

    interface I {
        fun d(a: Boolean) = if (a) { 1 } else 2
    }

    val literal = object : I {
        override fun d(a: Boolean) = if (a) { 3 } else 4
    }

    @Ann(if (true) { 1 } else 2)
    fun annotated() = Unit
}

fun localFunctions(a: Boolean, b: Boolean) {
    fun inner() = if (a) { 1 } else 2
    fun inner2() {
        if (a) { println() } else if (b) println() else { println() }
    }
    val lam = { if (a) { 1 } else 2 }
    val lam2 = { x: Int -> if (a) x else { 2 } }
    val anon = fun(): Int { return if (a) { 1 } else 2 }
    val anon2 = fun() = if (a) 1 else 2
    run label@{ if (a) { return@label } else return@label }
    listOf(1).forEach { if (it > 0) { println() } }
}

fun tryAndWhen(a: Boolean, b: Boolean, n: Int): Int {
    val t = try { if (a) { 1 } else 2 } catch (e: Exception) { if (b) 1 else { 2 } } finally { if (a) { println() } }
    val w = when (if (a) { 1 } else 2) {
        1 -> if (b) { 1 } else 2
        2 -> { if (b) { 1 } else { 2 } }
        else -> 3
    }
    when {
        if (a) { true } else false -> println()
        a -> { if (b) println() }
        n in (if (a) { 1 } else 2)..3 -> println()
        else -> println()
    }
    do if (a) { println() } else println() while (b)
    while (if (a) { true } else b) { break }
    for (i in if (a) { 0..1 } else 2..3) { if (i > 0) { continue } else continue }
    return if (a) throw IllegalStateException() else { 1 }
}

fun elseShapes(a: Boolean, b: Boolean, c: String?, d: String, n: Int, l: List<Int>) {
    var x = 0
    // else is something chained: not a branch.
    val e1 = if (a) { d } else c?.trim()?.length
    val e2 = if (a) { d } else c!!.trim()
    val e3 = if (a) { n } else n shl 1
    val e4 = if (a) { true } else n in l
    val e5 = if (a) { true } else n !in l
    val e6 = if (a) { true } else a && b
    val e7 = if (a) { true } else a || b
    val e8 = if (a) { true } else n == 1
    val e9 = if (a) { true } else n === 1
    val e10 = if (a) { 1..2 } else 1..n
    val e11 = if (a) { 1..2 } else 1..<n
    if (a) { x = 1 } else x += 2
    if (a) { x = 1 } else x -= 2
    val e12 = if (a) { 1 } else if (b) { 2 } else n + 1
    val e13 = if (a) { n } else n to 1
    // else is something else: a branch.
    val f1 = if (a) { n } else l[0]
    val f2 = if (a) { n } else l[0] + 1
    val f3 = if (a) { n } else n++
    val f4 = if (a) { n } else ++x
    val f5 = if (a) { d } else "$d"
    val f6 = if (a) { d } else c::class
    val f7 = if (a) { d } else c::toString
    val f8 = if (a) { d } else String::class
    val f9 = if (a) { d } else this@elseShapes
    val f10 = if (a) { d } else object {}
    val f11 = if (a) { d } else fun() {}
    val f12 = if (a) { d } else return
    val f13 = if (a) { d } else throw Exception()
    val f14 = if (a) { d } else try { 1 } finally { }
    val f15 = if (a) { d } else when { else -> 1 }
    val f16 = if (a) { d } else c as? String
    val f17 = if (a) { d } else c !is String
    val f18 = if (a) { d } else lbl@ c.toString()
    val f19 = if (a) { d } else @Ann c.toString()
    val f20 = if (a) { d } else (c.toString())
    val f21 = if (a) { d } else l.map { it }
    val f22 = if (a) { d } else l.map { it }.first()
    val f23 = if (a) { d } else null
    val f24 = if (a) { d } else 'c'
    val f25 = if (a) { d } else 1.5
    val f26 = if (a) { d } else true
    val f27 = if (a) { d } else [1, 2]
    val f28 = if (a) { d } else super.toString()
    val f29 = if (a) { d } else this.toString()
    val f30 = if (a) { d } else this
    // then is chained: still a branch.
    val g1 = if (a) c.toString() else { d }
    val g2 = if (a) c ?: d else { d }
    if (a) x = 1 else { x = 2 }
    val g3 = if (a) n + 1 else { n }
}

fun chained(a: Boolean, b: Boolean, c: String?, n: Int) {
    // The whole `if` under an operator: the chain hangs off the if-else.
    val h1 = if (a) { "x" } else { "y" }.length
    val h2 = if (a) "x" else { "y" }.length
    val h3 = if (a) c else { null } ?: "z"
    val h4 = (if (a) { 1 } else 2) + 1
    val h5 = if (a) { 1 } else 2 + if (b) 3 else { 4 }
    val h6 = if (a) 1 else if (b) 2 else { 3 }.inc()
    val h7 = if (a) { 1 } else if (b) { 2 } else 3.inc()
    val h8 = if (a) { 1 } else if (b) 2 else 3.inc()
}

fun layouts(a: Boolean, b: Boolean) {
    if (a) println() else
        println()
    if (a) { println() } else
        println()
    if (a) println(); else println()
    if (a) { println() }; else println()
    if (a) println()
    ; else println()
    if (a
    ) println() else { println() }
    if (
        a
    ) { println() } else println()
    if (a) println() else if (b
    ) println() else { println() }
    if (a) { println() } else if (b) { println() } else println(
    )
    if (a) { println() } else {
    }
    if (a) {} else {}
    if (a) {} else println()
    if (a) { ; } else println()
    if (a) { println(); } else println()
    if (a) { ; println() } else println()
    if (a) { /* nothing */ } else println()
    if (a) { // nothing
    } else println()
    if (a) /* c */ { println() } /* c */ else /* c */ println()
    if /* c */ (a) { println() } else println()
		if (a) { println() } else println()
	if (a) println() else	{ println() }
    val é = "é"; if (a) { "ü" } else "ö"
    val s = "éé"; if (a) "é" else { "ö" }
    /* é */ if (a) { 1 } else 2
    if (a) "éü" else { "ü" }
}

fun elseIfShapes(a: Boolean, b: Boolean, c: Boolean) {
    if (a) println() else if (b) println() else if (c) { println() } else println()
    if (a) { println() } else if (b) { println() } else if (c) { println() }
    if (a) println() else if (b) println() else if (c) println()
    if (a) { println() } else (if (b) println() else { println() })
    if (a) { println() } else l@ if (b) println() else { println() }
    if (a) { println() } else @Ann if (b) println() else { println() }
    if (a) { println() } else { if (b) println() else { println() } }
    if (a) println() else
        if (b) { println() } else println()
    if (a) {
        println()
    } else if (b)
        println()
    else if (c) {
        println()
    } else
        println()
    if (a) if (b) if (c) { println() } else println() else { println() } else println()
    if (a) { println() } else if (b) else { println() }
    if (a) println() else if (b) ; else { println() }
    if (a) println() else if (b) { println() } else ;
}

fun nestedConditions(a: Boolean, b: Boolean) {
    if (if (a) { b } else a) { println() } else if (if (b) a else { b }) println()
    if (run { if (a) { b } else a }) println()
    if (a) { if (b) { println() } else println() }
    if (a) { if (b) println() } else println()
    if (a) run { if (b) { println() } else println() } else println()
    if (a) { println(); if (b) { println() } else println() } else println()
}

val topLevel = if (System.nanoTime() > 0) { 1 } else 2
val topLevelLambda = { a: Boolean -> if (a) 1 else { 2 } }
fun expressionBody(a: Boolean) = if (a) { 1 } else 2
fun String.ext(a: Boolean) = if (a) { this } else ""
infix fun Int.inf(a: Boolean) = if (a) this else { 0 }
operator fun Boolean.not() = if (this) false else { true }
fun <T> generic(a: Boolean, x: T, y: T): T = if (a) { x } else y
fun `back ticked`(`if`: Boolean) = if (`if`) { 1 } else 2

@Suppress("BracesOnIfStatements")
class SuppressedClass {
    fun f(a: Boolean) = if (a) { 1 } else 2
}

class PartlySuppressed {
    @Suppress("BracesOnIfStatements")
    val x = if (true) { 1 } else 2
    val y = if (true) { 1 } else 2
    fun f(a: Boolean) {
        @Suppress("BracesOnIfStatements")
        val z = if (a) { 1 } else 2
        @Suppress("BracesOnIfStatements") if (a) { println() } else println()
        val w = @Suppress("BracesOnIfStatements") if (a) { 1 } else 2
        val v = if (a) @Suppress("BracesOnIfStatements") { 1 } else 2
        val u = if (a) 1 else @Suppress("BracesOnIfStatements") { 2 }
    }
}

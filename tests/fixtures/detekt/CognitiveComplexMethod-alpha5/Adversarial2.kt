package mix

infix fun Int.f(x: Int): Int = if (x > 0) this f (x - 1) else 0

operator fun Int.plus(s: String): Int = if (s.isEmpty()) this else this + s.drop(1)

context(c: Int)
fun ctx(x: Int): Int = if (x > c) ctx(x - 1) else 0

context(c: Int)
fun ctx0(): Int = if (c > 0) ctx0() else 0

fun guards(x: Any, a: Boolean, b: Boolean) {
    when (x) {
        is String if a && b -> println()
        is Int if (if (a) b else a) -> println()
        in 1..2, !in 3..4 -> {}
        else if a || b -> {}
        else -> {}
    }
}

fun refs(x: Int): Int {
    val r = ::refs
    val k = refs::class
    return r(x) + refs(x)!!
}

fun dollars(a: Boolean) = $$"x$${if (a) 1 else 2}y${if (a) 1 else 2}"

fun tryExpr(a: Boolean): Int = try { if (a) 1 else 2 } catch (e: Exception) { if (a) 3 else 4 } finally { if (a) println() }

fun lambdaJumps(xs: List<Int>) {
    for (x in xs) {
        xs.forEach { if (it > x) break }
        xs.forEach { if (it < x) continue }
    }
}

fun destructFor(m: Map<Int, Int>) { for ((k, v) in m) { if (k > v) {} } }

fun nestedLambdas(a: Boolean) = run { run { run { if (a) { if (a) {} } } } }

fun whenNoSubject(a: Int) = when {
    a > 1 && a < 5 -> 1
    a > 5 || a < -5 -> 2
    else -> 3
}

fun String.extRec(): String = if (isEmpty()) this else drop(1).extRec()

fun defaults(a: Boolean = true && false, b: () -> Int = { if (a) 1 else 2 }) {}

@Target(AnnotationTarget.FUNCTION) annotation class Ann(val v: Boolean)
@Ann(true && false || true)
fun annotated() {}

fun ifChain(x: Int) {
    if (x == 1) {} else if (x == 2) {} else if (x == 3) {} else {}
    val y = if (x == 1) 1 else if (x == 2) 2 else 3
}

value class V(val x: Int) {
    fun f(): Int = if (x > 0) V(x - 1).f() else 0
}

fun interface Fi { fun run(a: Boolean): Int }
val fi = Fi { a -> if (a) 1 else 2 }

typealias T = (Int) -> Int
val t: T = fun(x: Int): Int { return if (x > 0) 1 else 0 }

class Ctor(a: Boolean) {
    constructor(a: Int) : this(if (a > 0) true else false) {
        if (a > 1) {}
    }
    init { if (a) { while (a) {} } }
    val p: Int
        get() { return if (true && false) 1 else 0 }
}

fun localGeneric() {
    fun <T> g(t: T): T = if (t == null) g(t) else t
}

fun elvisChain(a: Int?, b: Int?, c: Int?) = a ?: b ?: c ?: 0

fun neg(a: Boolean, b: Boolean, c: Boolean) = !(a && b) && !(b || c) || !a

fun nonLocal(xs: List<Int>): Int {
    xs.forEach { if (it == 0) return it }
    return -1
}

fun throwing(a: Boolean): Nothing = if (a) throw IllegalStateException() else TODO()

fun withSuper() = object : Any() {
    override fun toString(): String = if (true) super.toString() else ""
}

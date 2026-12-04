package fixtures.throwscount

import java.io.IOException

fun emptyBody() {}

fun noBody() = Unit

fun expressionBody(x: Int): Int = if (x == 1) throw IOException() else if (x == 2) throw IOException() else throw IOException()

fun f2(x: Int) {
    when (x) {
        1 -> throw IOException()
        2 -> throw IOException()
    }
}

fun f1(x: Int) {
    when (x) {
        1 -> throw IOException()
        2 -> throw IOException()
        3 -> throw IOException()
    }
}

open class Base {
    open fun f3(x: Int) {}
}

class Derived : Base() {
    override fun f3(x: Int) {
        when (x) {
            1 -> throw IOException()
            2 -> throw IOException()
            3 -> throw IOException()
        }
    }

    fun withSuper(x: Int?) {
        super.f3(1)
        if (x == null) throw IOException()
        if (x == 1) throw IOException()
        if (x == 2) throw IOException()
        throw IOException()
    }

    val property: Int
        get() {
            if (hashCode() == 1) throw IOException()
            if (hashCode() == 2) throw IOException()
            throw IOException()
        }

    init {
        if (hashCode() == 1) throw IOException()
        if (hashCode() == 2) throw IOException()
        throw IOException()
    }

    constructor() {
        if (hashCode() == 1) throw IOException()
        if (hashCode() == 2) throw IOException()
        throw IOException()
    }

    fun `back ticked`(x: Int) {
        if (x == 1) throw IOException()
        if (x == 2) throw IOException()
        throw IOException()
    }
}

fun foo(x: Int) {
    fun bar(x: Int) {
        when (x) {
            1 -> throw IOException()
            2 -> throw IOException()
            3 -> throw IOException()
        }
    }
    return bar(x)
}

fun f4(x: String?) {
    val denulled = x ?: throw IOException()
    val int = x?.toInt() ?: throw IOException()
    val double = x?.toDouble() ?: throw IOException()
}

fun elvisGuard(x: Int?): Int {
    val y = x ?: throw Exception()
    when (x) {
        5 -> println("x=5")
        4 -> throw Exception()
    }
    throw Exception()
}

fun ifGuard(x: Int?): Int {
    if(x == null) throw Exception()
    when (x) {
        5 -> println("x=5")
        4 -> throw Exception()
    }
    throw Exception()
}

fun interleaved(a: Int?, b: Int?): Int {
    val first = a.toString()
    if (a == null) throw IllegalArgumentException()
    val second = b.toString()
    if (b == null) throw IllegalArgumentException()
    throw IllegalStateException(first + second)
}

fun annotatedGuard(a: Int?, b: Int?, c: Int?): Int {
    if (a == null) throw IllegalArgumentException()
    @Suppress("DEPRECATION")
    if (b == null) throw IllegalArgumentException()
    if (c == null) throw IllegalArgumentException()
    throw IllegalStateException()
}

fun tooComplicated(x: Int): Int {
    if (x < 4) {
        println("x x is less than 4")
        if (x < 2) {
            println("x is also less than 2")
            throw Exception()
        }
        throw Exception()
    }
    when (x) {
        5 -> println("x=5")
        4 -> throw Exception()
    }
    throw Exception()
}

fun ifGuardNotFirst(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> throw Exception()
    }
    if (x < 4) throw Exception()
    throw Exception()
}

fun elvisGuardNotFirst(x: Int?): Int {
    when (x) {
        5 -> println("x=5")
        4 -> throw Exception()
    }
    val y = x ?: throw Exception()
    throw Exception()
}

fun multipleGuards(a: Int?, b: Any?, c: Int?) {
    if(a == null) throw Exception()
    val models = b as? Int ?: throw Exception()
    val position = c?.takeIf { it != -1 } ?: throw Exception()
    if(b !is String) {
        println("b is not a String")
        throw Exception()
    }

    throw Exception()
}

// --- more shapes ---

fun inLambdas(list: List<Int>) {
    list.forEach {
        if (it == 1) throw IOException()
        if (it == 2) throw IOException()
    }
    run { throw IOException() }
}

fun inAnonymous(x: Int) {
    val f = fun(y: Int) {
        if (y == 1) throw IOException()
        if (y == 2) throw IOException()
        throw IOException()
    }
    f(x)
}

val topLevelAnonymous = fun(y: Int) {
    if (y == 1) throw IOException()
    if (y == 2) throw IOException()
    throw IOException()
}

fun inLocalObject(x: Int) {
    val o = object {
        val p: Int
            get() {
                if (x == 1) throw IOException()
                throw IOException()
            }

        init {
            if (x == 2) throw IOException()
        }

        fun member() {
            if (x == 1) throw IOException()
            if (x == 2) throw IOException()
            throw IOException()
        }
    }
}

fun inExpressions(x: Int?): Int {
    val a = x ?: throw IOException()
    val b = if (a > 1) a else throw IOException()
    val c = try { b } catch (e: Exception) { throw IOException(e) } finally { println() }
    return a + b + c
}

fun returnsAreNotThrows(x: Int?): Int {
    if (x == null) return 0
    if (x == 1) throw IOException()
    if (x == 2) throw IOException()
    throw IOException()
}

fun guardWithElse(a: Int?): Int {
    if (a == null) throw IOException() else println()
    if (a == 1) throw IOException()
    throw IOException()
}

fun guardThrowInArgument(a: Int?): Int {
    println(a ?: throw IOException())
    if (a == 1) throw IOException()
    throw IOException()
}

fun guardDestructuring(a: Int?, b: Int?): Int {
    val (p, q) = Pair(a, b)
    if (p == null) throw IOException()
    if (q == null) throw IOException()
    throw IOException()
}

fun guardNestedThrow(a: Int?): Int {
    if (a == null) throw IllegalStateException(a ?: throw IOException())
    if (a == 1) throw IOException()
    throw IOException()
}

fun guardOnlyGuards(a: Int?) {
    if (a == null) throw IOException()
    if (a == 1) throw IOException()
    if (a == 2) throw IOException()
}

interface WithDefault {
    fun m(x: Int): Int {
        if (x == 1) throw IOException()
        if (x == 2) throw IOException()
        throw IOException()
    }
}

/** Documented. */
@Suppress("unused")
private suspend inline fun <reified T> String.complex(x: Int): Int {
    if (x == 1) throw IOException()
    if (x == 2) throw IOException()
    throw IOException()
}

@Suppress("ThrowsCount")
fun suppressed(x: Int): Int {
    if (x == 1) throw IOException()
    if (x == 2) throw IOException()
    throw IOException()
}

// Adversarial cases: the construct in every position, odd trees, odd layouts.
@file:Suppress("unused")

package adversarial

annotation class Ann(val v: Int = 0)

sealed interface S
data class P(val n: Int) : S
object Q : S

class Positions(val x: Int, val s: S) {
    val p1 = when (x) { 1 -> { 1 } else -> 2 }
    val p2 by lazy { when (x) { 1 -> { 1 } else -> 2 } }
    val p3: Int
        get() = when (x) { 1 -> { 1 } else -> 2 }
    var p4: Int = 0
        set(value) {
            field = when (x) {
                1 -> { value }
                else -> 0
            }
        }

    init {
        when (x) { 1 -> { println() } else -> println() }
        when (x) {
            1 -> println()
            else -> { println() }
        }
    }

    constructor(a: Boolean) : this(when (a) { true -> { 1 } else -> 2 }, Q)

    fun defaults(y: Int = when (x) { 1 -> { 1 } else -> 2 }, z: Int = when (x) {
        1 -> 1
        else -> { 2 }
    }) = when { y > z -> { y } else -> z }

    fun template() = "a ${when (x) { 1 -> { "x" } else -> "y" }} b ${when (x) { 1 -> "x" else -> "y" }}"

    fun rawTemplate() = """
        ${when (x) { 1 -> { "x" } else -> "y" }}
        ${when (x) {
            1 -> { "x" }
            else -> "y"
        }}
    """

    companion object {
        fun g(a: Boolean) = when (a) { true -> { 1 } false -> { 2 } }
    }

    enum class E(val n: Int) {
        A(when { true -> { 1 } else -> 2 }) {
            override fun f(a: Int) = when (a) { 1 -> { 1 } else -> 2 }
        },
        B(2);

        open fun f(a: Int): Int = when (a) { 1 -> 1 else -> { 2 } }
    }

    val literal = object : Any() {
        override fun toString() = when (x) { 1 -> { "3" } else -> "4" }
    }

    @Ann(when { true -> { 1 } else -> 2 })
    fun annotated() = Unit
}

fun guards(s: S, x: Any?, flag: Boolean) {
    when (s) {
        is P if s.n > 0 -> { println() }
        is P if listOf(1).any { e -> e == s.n } -> println()
        is P -> println()
        Q -> { println(); println() }
    }
    when (s) {
        is P if s.n > 0 ->
            println()
        is P if flag
            -> { println() }
        else if flag -> println()
        else -> { println() }
    }
    when (x) { is String if x.isEmpty() -> { 1 } else -> 2 }
}

fun arrowsElsewhere(x: Any?, n: Int) {
    // Arrows inside the conditions are not the branch's arrow.
    when (x) {
        listOf(1).map { e -> e } -> { println() }
        is Function1<*, *> -> println()
        run { -> 1 } -> { println() }
        else -> println()
    }
    when {
        listOf(1).any { e -> e == n } -> { println() }
        x is String && x.any { c ->
            c == 'a'
        } -> println()
        else -> println()
    }
    val f = when (x) {
        is String -> fun(a: Int): (Int) -> Int = { b -> a + b }
        else -> { a -> { b: Int -> a + b } }
    }
    val g = when (n) { 1 -> { a -> a } else -> { a, b -> a + 1 } }
}

fun lambdasInBlocks(n: Int): Any = when (n) {
    1 -> { { 1 } }
    2 -> { { -> 1 } }
    3 -> { { a: Int -> a } }
    4 -> { ({ 1 }) }
    5 -> { @Ann { 1 } }
    6 -> { l@ { 1 } }
    7 -> { { 1 }() }
    8 -> { { 1 }.invoke() }
    9 -> { run { 1 } }
    10 -> { fun() = 1 }
    11 -> { object {} }
    12 -> { {} }
    13 -> { { } }
    14 -> { { /* c */ } }
    15 -> { /* c */ { 1 } /* c */ }
    16 -> { { a: Int, b: Int -> a + b } }
    17 -> { { _ -> 1 } }
    18 -> { { it } }
    19 -> { ; { 1 } }
    20 -> { { 1 } ; }
    21 -> { -> 1 }
    22 -> { a -> a }
    else -> {}
}

fun lambdasOnly(n: Int): Any = when (n) { 1 -> { { 1 } } 2 -> { { 2 } } else -> { {} } }
fun lambdasAndBare(n: Int): Any = when (n) { 1 -> { { 1 } } 2 -> 2 else -> {} }
fun lambdasAndBraces(n: Int): Any = when (n) { 1 -> { { 1 } } 2 -> { 2 } else -> {} }
fun emptyAndBare(n: Int) { when (n) { 1 -> {} 2 -> println() else -> {} } }
fun emptyAndBraces(n: Int) { when (n) { 1 -> {} 2 -> { println() } else -> {} } }
fun arrowLambdaAndBare(n: Int): Any = when (n) { 1 -> { { -> 1 } } else -> 2 }

fun bodies(n: Int, a: Boolean, l: List<Int>): Any? {
    when (n) { 1 -> return 1; 2 -> { return 2 } 3 -> throw Exception() else -> { throw Exception() } }
    when (n) { 1 -> l@ { println() } else -> println() }
    when (n) { 1 -> @Ann { println() } else -> println() }
    when (n) { 1 -> (println()) else -> { (println()) } }
    when (n) { 1 -> if (a) { println() } else { println() } else -> println() }
    when (n) { 1 -> if (a) { println() } else { println() } else -> { println() } }
    when (n) { 1 -> try { println() } finally { } else -> println() }
    when (n) { 1 -> for (i in l) { println() } 2 -> while (a) { } 3 -> do { } while (a) else -> println() }
    when (n) { 1 -> when (a) { true -> { println() } else -> println() } else -> { when (a) { true -> println() else -> println() } } }
    when (n) { 1 -> l.forEach { println() } else -> { l.forEach { println() } } }
    when (n) { 1 -> object { }; else -> { object { } } }
    when (n) { 1 -> fun() { }; else -> { fun() { } } }
    when (n) { 1 -> { val y = 1; println(y) } else -> { println() } }
    when (n) { 1 -> { println() ; } else -> println() }
    when (n) { 1 -> { ; } else -> println() }
    when (n) { 1 -> { ; println() ; } 2 -> { println() ; println() } else -> println() }
    when (n) {
        1 -> { val y = 1
            println(y) }
        2 -> { println() }
        else -> { }
    }
    when (n) {
        1 -> {
            fun local() = 1
        }
        2 -> {
            class Local
        }
        else -> println()
    }
    return null
}

fun multiLineDetection(n: Int, a: Boolean, b: Boolean, l: List<Int>) {
    // Line breaks before the arrow only: single-line.
    when (n) {
        1,
        2,
        -> println()
        in l
        -> { println() }
        else
        -> println()
    }
    when {
        l.any {
            it > 1
        } -> println()
        else -> { println() }
    }
    when (
        n
    ) { 1 -> println() else -> { println() } }
    // Line breaks after the arrow: multi-line.
    when (n) { 1 ->
        println() else -> { println() } }
    when (n) { 1 -> println() else -> {
        println() } }
    when (n) { 1 -> println() else -> { println()
    } }
    when (n) { 1 -> println() else -> l.forEach {
        println() } }
    when (n) { 1 -> "a" else -> { """
        b""" } }
    when (n) { 1 -> "a" else -> { "${
        n}" } }
    when (n) { 1 -> println() else -> { println() } /* outside
        */ }
    when (n) { 1 -> println() /* outside
        */ else -> { println() } }
    when (n) { 1 -> println() else /* before arrow
        */ -> { println() } }
    when (n) { 1 -> println() else -> { println() /* inside
        */ } }
    when (n) { 1 -> println() else -> /* after arrow */ { println() } }
    when (n) { 1 -> println(); 2 -> { println() }; else -> { println() };
    }
    when (n) {
        1 -> println() 2 -> { println() } else -> { println() } }
}

fun layouts(n: Int) {
		when (n) { 1 -> { println() } else -> println() }
	when (n) { 1 -> println()	else	->	{ println() } }
    val é = "é"; when (n) { 1 -> { "ü" } else -> "ö" }
    when (n) { 1 -> "é" else /* ü */ -> { "ö" } }
    when(n){1->{println()}else->println()}
    when(n){1->println();else->{println()}}
    when (n) { 1 -> { println() } else -> println() }; when (n) { 1 -> println() else -> { println() } }
    when (n) { 1 -> when (n) { 2 -> { println() } else -> println() } else -> { println() } }
    when (n) {
        1 -> when (n) { 2 -> { println() } else -> println() }
        else -> println()
    }
    when (n) {
        1 -> when (n) {
            2 -> println()
            else -> println()
        }
        else -> { println() }
    }
}

fun subjects(x: Any?, n: Int) {
    when (val y = x) { is Int -> { println(y) } else -> println() }
    when (@Ann val y = x) { is Int -> { println(y) } else -> println() }
    when (val y = when (n) { 1 -> { "a" } else -> "b" }) { "a" -> println(y) else -> { println() } }
    when (when (n) { 1 -> { 1 } else -> 2 }) { 1 -> println() else -> println() }
    when (x) { is Int, is Long -> { println() } !is String, null -> println(); in 1..2, !in 3..4 -> { println() } else -> println() }
}

val topLevel = when (System.nanoTime()) { 0L -> { 1 } else -> 2 }
val topLevelLambda = { n: Int -> when (n) { 1 -> 1 else -> { 2 } } }
fun expressionBody(n: Int) = when (n) { 1 -> { 1 } else -> 2 }
fun Int.ext() = when (this) { 1 -> { 1 } else -> 2 }
infix fun Int.inf(a: Int) = when (a) { 1 -> this else -> { 0 } }
fun <T> generic(a: T, x: T, y: T): T = when (a) { x -> { x } else -> y }
fun `back ticked`(`when`: Int) = when (`when`) { 1 -> { 1 } else -> 2 }

@Suppress("BracesOnWhenStatements")
class SuppressedClass {
    fun f(n: Int) = when (n) { 1 -> { 1 } else -> 2 }
}

class PartlySuppressed {
    @Suppress("BracesOnWhenStatements")
    val x = when (1) { 1 -> { 1 } else -> 2 }
    val y = when (1) { 1 -> { 1 } else -> 2 }
    fun f(n: Int) {
        @Suppress("BracesOnWhenStatements")
        val z = when (n) { 1 -> { 1 } else -> 2 }
        @Suppress("BracesOnWhenStatements") when (n) { 1 -> { println() } else -> println() }
        val w = @Suppress("BracesOnWhenStatements") when (n) { 1 -> { 1 } else -> 2 }
        val v = when (n) { 1 -> @Suppress("BracesOnWhenStatements") { 1 } else -> 2 }
        val u = when (n) { 1 -> 1 else -> { @Suppress("BracesOnWhenStatements") 2 } }
    }
}

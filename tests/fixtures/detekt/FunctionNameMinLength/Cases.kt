package cases

fun a() = 3

fun four() = 3

fun three() = 3

class C : I {
    override fun tooShortButShouldNotBeReportedByDefault() {}
    override fun b() {}
}
interface I { @Suppress("FunctionNameMinLength") fun tooShortButShouldNotBeReportedByDefault(); fun b() }

data class Point2D(var x: Int = 0, var y: Int = 0) {
    operator fun plus(another: Point2D): Point2D =
        Point2D(x = x + another.x, y = y + another.y)
    operator fun op(another: Point2D) {}
    infix fun to(another: Point2D) {}
    fun go() {}
}

// At the limit, and one under.
fun ab() {}
fun abc() {}
fun abcd() {}
fun abcde() {}

// The length is that of the name without its backticks.
fun `a`() {}
fun `ab`() {}
fun `abc`() {}
fun `a b`() {}
fun `a bcd`() {}
fun `is`() {}

// The length counts UTF-16 units.
fun ä() {}
fun äö() {}
fun äöü() {}
fun äöüä() {}
fun äöüäö() {}
fun 字() {}
fun 字字字() {}
fun _() {}
fun __() {}

@Suppress("FunctionNameMinLength")
fun s1() {}

@Suppress("FunctionMinNameLength")
fun s2() {}

// Where the finding is.
/** Documented. */
@Deprecated("x")
private inline fun <reified T> String.x(): T = TODO()
fun
y() {}

// Anonymous functions have no name.
val anonymous = fun() {}

// Quirk: nothing inside a function is visited.
fun outer() {
    fun l1() {}
    val o = object {
        fun l2() {}
    }
    class Local {
        fun l3() {}
    }
    val l = { fun l4() {} }
}
fun expression() = object { fun l5() {} }
fun withDefault(x: () -> Unit = { fun l6() {} }) {}

// But inside anything else it is.
val property = object {
    fun v1() {}
}
val lambda = {
    fun v2() {}
}
val getter: Int
    get() {
        fun v3() {}
        return 1
    }
class Outer(val x: Int = run { fun v4() {}; 1 }) {
    init {
        fun v5() {}
    }
    constructor() : this(1) {
        fun v6() {}
    }
    class Nested {
        fun v7() {}
    }
    companion object {
        fun v8() {}
    }
    val p = object : I {
        override fun tooShortButShouldNotBeReportedByDefault() {}
        override fun b() {}
        fun v9() {}
    }
    fun member() {
        fun l7() {}
    }
}
enum class E {
    A {
        fun e1() {}
    }
}
interface J {
    fun j1()
    fun String.j2()
}

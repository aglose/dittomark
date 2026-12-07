package case01

open class Base {
    open fun over(x: Int) {}
}

class Sub : Base() {
    override fun over(x: Int) {}
}

class Bar(val x: Int, val y: String) {
    constructor(x: Int) : this(x, "")
}

fun foo(a: Int, b: String = "") {}
fun foo(a: Int, block: () -> Unit) {}
fun noReason(x: Int) {}

fun test(sub: Sub) {
    foo(a = 1)
    foo(1)
    foo(1, b = "x")
    foo(1) {}
    Bar(x = 1, y = "a")
    Bar(1, "a")
    Bar(x = 1)
    sub.over(x = 1)
    sub.over(1)
    noReason(x = 2)
    noReason(2)
}

@Suppress("ForbiddenNamedParam")
fun suppressed() {
    foo(a = 1)
}

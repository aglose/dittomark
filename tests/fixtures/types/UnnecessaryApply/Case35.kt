package c35

class C {
    var p = 0
    fun f() {}
}

fun act(a: () -> Unit) = a()
fun <R> res(a: () -> R): R = a()
fun anyRes(a: () -> Any?) = a()
fun withRecv(c: C, a: C.() -> Unit) = c.a()
fun two(a: () -> Unit, b: () -> Int) {}
fun sus(a: suspend () -> Unit) {}

fun f(c: C) {
    act { c.apply { p = 1 } }
    res { c.apply { p = 2 } }
    anyRes { c.apply { p = 3 } }
    withRecv(c) { c.apply { p = 4 } }
    two({ c.apply { p = 5 } }, { c.apply { p = 6 } })
    sus { c.apply { p = 7 } }
    val a: () -> Unit = { c.apply { p = 8 } }
    val b: () -> C = { c.apply { p = 9 } }
    val d: (Int) -> Unit = { c.apply { p = 10 } }
    val e: C.() -> Unit = { apply { p = 11 }.f() }
    val g = { c.apply { p = 12 } }
    val h: () -> Any = { c.apply { p = 13 } }
    Thread { c.apply { p = 14 } }
    Runnable { c.apply { p = 15 } }
    listOf(1).forEach { c.apply { p = it } }
    listOf(1).map { c.apply { p = it } }
    listOf(1).onEach { c.apply { p = it } }
    listOf(1).also { c.apply { p = 16 } }
    listOf(1).let { c.apply { p = 17 } }
    listOf(1).run { c.apply { p = 18 } }
    with(c) { c.apply { p = 19 } }
    c.run { apply { p = 20 }.f() }
    c.let { it.apply { p = 21 } }
    c.also { it.apply { p = 22 } }
}

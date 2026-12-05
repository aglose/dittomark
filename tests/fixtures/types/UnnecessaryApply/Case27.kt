package c27

class C {
    var p = 0
    fun f() {}
    fun g(x: () -> Unit) {}
    fun k(x: C.() -> Unit) {}
}

fun test(c: C, d: C) {
    c.apply { g { p = 1 } }
    c.apply { g { f() } }
    c.apply { k { p = 1 } }
    c.apply { k { this.p = 1 } }
    c.apply { with(d) { p } }
    c.apply { with(d) { this } }
    c.apply { d.apply { p } }
    c.apply { run { p } }
    c.apply { listOf(1).forEach { p } }
    c.apply { listOf(1).map { it + p } }
    c.apply { listOf(p).forEach { println(it) } }
    c.apply { object { val z = p } }
}

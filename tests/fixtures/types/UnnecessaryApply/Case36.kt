package c36

class C {
    var p = 0
    var q = 0
    fun f() {}
}

fun f(c: C, d: C) {
    c.apply { d.p }
    c.apply { d.f() }
    c.apply { d.apply { p } }
    c.apply { d.apply { q = 1 } }
    c.apply { with(d) { p } }
    c.apply { p.let { it } }
    c.apply { p.let { q } }
    c.apply { p.let { q + it } }
    c.apply { f().let { println(it) } }
    c.apply { listOf(p, q) }
    c.apply { println(p.toString()) }
    c.apply { p.toString().length }
    c.apply { this.p.toString() }
    c.apply { this.apply { p = 1 } }
    c.apply { this.also { it.p = 1 } }
    c.apply { c.apply { p = 1 } }
    c.apply { p = d.p }
    c.apply { p = q }
    c.apply { this.p = p }
    c.apply { d.p = 1 }
    c.apply { d.p = p }
    c.apply { c.p = 1 }
}

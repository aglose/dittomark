package c24

class C {
    var p = 0
    var s: String? = null
    var a = IntArray(1)
    val c: C? = null
    fun f() {}
    fun g(x: Int) = x
    fun <T> h(x: T) = x
}

fun test(c: C, x: Int) {
    c.apply { p }
    c.apply { f() }
    c.apply { g(1) }
    c.apply { g(x) }
    c.apply { g(p) }
    c.apply { h<String>("a") }
    c.apply { this }
    c.apply { this.p }
    c.apply { this.f() }
    c.apply { p.plus(1) }
    c.apply { p = 1 }
    c.apply { p += 1 }
    c.apply { this.p = 1 }
    c.apply { a[0] = 1 }
    c.apply { a[p] = 1 }
    c.apply { a[0] }
    c.apply { s?.length }
    c.apply { s!! }
    c.apply { (p) }
    c.apply { -p }
    c.apply { p + 1 }
    c.apply { "$p" }
    c.apply { ::f }
    c.apply { p::class }
    c.apply { c?.p }
    c.apply { x }
    c.apply { x.plus(1) }
    c.apply { x = 1 }
    c.apply { println() }
    c.apply { println(p) }
    c.apply { listOf(p) }
}

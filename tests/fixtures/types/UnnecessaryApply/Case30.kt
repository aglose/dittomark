package c30

class C {
    var p = 0
    fun f() {}
}

fun test(c: C?, d: C) {
    c?.apply { p = 1 }
    c?.apply { f() }
    c?.apply { this }
    d?.apply { p = 2 }
    d.apply { p = 3 }
    c?.apply { p = 4 }?.f()
    val x = c?.apply { p = 5 }
    c!!.apply { p = 6 }
    (c)?.apply { p = 7 }
    (d).apply { p = 8 }
    d.apply({ p = 9 })
    d.apply(fun C.() { p = 10 })
    d.apply lbl@{ p = 11 }
    d.apply @Suppress("x") { p = 12 }
    d.apply { }
    d.apply { p = 13; p = 14 }
    d.apply { p = 14
    }
}

fun C.test2() {
    apply { p = 1 }
    this.apply { p = 2 }
    this@test2.apply { p = 3 }
    println()
    apply { p = 4 }
    println()
}

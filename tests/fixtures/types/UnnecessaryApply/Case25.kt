package c25

class C {
    var p = 0
    fun f() {}
}

class Outer {
    val q = 1
    var w = 2
    fun o() {}

    fun test(c: C) {
        c.apply { q }
        c.apply { o() }
        c.apply { w = 1 }
        c.apply { this@Outer.w = 1 }
        c.apply { this@Outer }
        c.apply { this@apply }
        c.apply { this@apply.p = 1 }
        c.apply { this }
        c.apply { f() }
        c.apply { p }
        c.apply { f(); }
    }

    fun C.ext(): Int = 1

    fun test2(c: C) {
        c.apply { ext() }
        c.apply { this.ext() }
    }
}

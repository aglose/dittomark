package c26

class C {
    var p = 0
    fun f() {}
}

fun C.ext() {}
val C.extp: Int get() = 1

fun test(c: C) {
    c.apply { ext() }
    c.apply { extp }
    c.apply { this.ext() }
    c.apply { this.extp }
    c.apply { c.f() }
    c.apply { c.p }
}

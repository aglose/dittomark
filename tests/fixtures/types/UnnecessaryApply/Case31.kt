package c31

class C {
    var p = 0
    fun f() {}
}

class D {
    fun apply(block: D.() -> Unit) {}
    var q = 0
}

fun <T> T.apply(x: Int): T = this

fun test(c: C, d: D) {
    d.apply { q = 1 }
    c.apply(1)
    c.apply { p = 2 }
    println()
}

fun test2(c: C) {
    kotlin.apply(c) { p = 3 }
    c.apply { p = 4 }
    println()
}

package app.pkg.other

import kotlin.assert

class Checker {
    fun assert(value: Boolean) {}
}

fun cheapSource(x: Int): Boolean = x > 0

fun usesKotlin(i: Int, c: Checker) {
    var y = i
    assert(y++ > 0)
    assert(run { true })
    assert(cheapSource(y))
    c.assert(y++ > 0)
    c.assert(run { true })
    kotlin.assert(y-- > 0)
}

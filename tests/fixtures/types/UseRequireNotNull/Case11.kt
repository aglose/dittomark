package c11

class Check {
    fun check(b: Boolean) {}
}

fun f(x: Int?, c: Check) {
    c.check(x != null)
    with(c) { check(x != null) }
    check(x != null)
}

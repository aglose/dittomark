package c38

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException("x").also { println(it) }
    if (a > 1) throw IllegalArgumentException("x").apply { println() }
}

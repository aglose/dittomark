package c20

fun f(a: Int) {
    if (a > 0) println() else if (a < -5) throw IllegalArgumentException("neg") else println()
}

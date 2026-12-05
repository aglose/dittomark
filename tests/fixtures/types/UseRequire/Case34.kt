package c34

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException("a" + "b")
    if (a > 1) throw IllegalArgumentException("""raw""")
    if (a > 2) throw IllegalArgumentException(message = "named")
    if (a > 3) throw IllegalArgumentException(message = null)
}

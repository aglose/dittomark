package c37

fun f(a: Int, c: Char, cs: CharSequence) {
    if (a > 0) throw IllegalArgumentException(c)
    if (a > 1) throw IllegalArgumentException(cs)
    if (a > 2) throw IllegalArgumentException(cs.toString())
}

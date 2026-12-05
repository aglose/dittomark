package c43

fun <T : CharSequence> f(a: Int, t: T, u: String) {
    if (a > 0) throw IllegalArgumentException(t.toString())
    if (a > 1) throw IllegalArgumentException(t)
    if (a > 2) throw IllegalArgumentException(u.let { it })
    if (a > 3) throw IllegalArgumentException(u.let { "$it" })
}

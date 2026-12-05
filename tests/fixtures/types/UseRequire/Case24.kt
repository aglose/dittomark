package c24

fun f(a: Int, e: Throwable, s: String, n: String?) {
    if (a > 0) throw IllegalArgumentException(e)
    if (a > 1) throw IllegalArgumentException("a", e)
    if (a > 2) throw IllegalArgumentException(s)
    if (a > 3) throw IllegalArgumentException(n)
    if (a > 4) throw IllegalArgumentException(e.message)
    if (a > 5) throw IllegalArgumentException(a.toString())
    if (a > 6) throw IllegalArgumentException("a" + a)
    if (a > 7) throw IllegalArgumentException(String.format("%d", a))
    if (a > 8) throw IllegalArgumentException(a)
    if (a > 9) throw IllegalArgumentException { "lambda" }
}

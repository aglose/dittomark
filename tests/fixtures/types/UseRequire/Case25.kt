package c25

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException(System.getenv("x"))
    if (a > 1) throw IllegalArgumentException(System.lineSeparator())
    if (a > 2) throw IllegalArgumentException(java.lang.String.valueOf(a))
}

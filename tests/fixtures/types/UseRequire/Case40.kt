package c40

fun f(a: Int) {
    if (a > 0)
        throw IllegalArgumentException("then on next line")
    else
        throw IllegalArgumentException("else on next line")
}

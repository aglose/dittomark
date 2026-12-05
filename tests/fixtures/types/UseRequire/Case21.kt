package c21

fun f(a: Int) {
    for (i in 0..a) throw IllegalArgumentException("loop")
    while (a > 3) { throw IllegalArgumentException("loop") }
    do throw IllegalArgumentException("loop") while (a > 1)
}

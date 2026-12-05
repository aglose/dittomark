package c46

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException("x")
    else if (a > 1) throw IllegalArgumentException("y")
    else throw IllegalArgumentException("z")
}

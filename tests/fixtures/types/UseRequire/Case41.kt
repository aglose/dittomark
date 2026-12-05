package c41

fun f(a: Int) {
    if (a > 0) {
        throw IllegalArgumentException("x")
    } else {
        throw IllegalArgumentException("y")
    }
}

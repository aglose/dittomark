package c26

class IllegalArgumentException(val m: String) : Exception(m)

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException("mine")
}

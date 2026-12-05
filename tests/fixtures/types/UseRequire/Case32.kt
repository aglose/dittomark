package c32

fun f(a: Int) {
    run { throw IllegalArgumentException("only in lambda") }
    run {
        if (a > 0) throw IllegalArgumentException("in lambda if")
    }
}

package c23

fun f(a: Int) {
    if (a > 0) { throw IllegalArgumentException("only") }
    if (a > 1) {
        throw java.lang.IllegalArgumentException("qualified")
    }
    if (a > 2) throw kotlin.IllegalArgumentException("qualified")
}

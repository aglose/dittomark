package c27

typealias IAE = IllegalArgumentException

fun f(a: Int) {
    if (a > 0) throw IAE("alias")
    if (a > 1) throw IllegalArgumentException("direct")
}

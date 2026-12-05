package c14

fun f(x: Int?, check: (Boolean) -> Unit, check: (Boolean) -> Unit) {
    check(x != null)
    check(x != null)
}

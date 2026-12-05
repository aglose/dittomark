package c14

fun f(x: Int?, check: (Boolean) -> Unit, require: (Boolean) -> Unit) {
    check(x != null)
    require(x != null)
}

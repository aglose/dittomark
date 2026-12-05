package c7

fun require(b: Boolean) {}

fun f(x: Int?) {
    require(x != null)
}

package c13

inline fun <reified T> f(x: T?) {
    require(x != null)
    require(x is T)
}

fun <T> g(x: T?) {
    require(x != null)
}

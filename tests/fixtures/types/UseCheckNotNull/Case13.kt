package c13

inline fun <reified T> f(x: T?) {
    check(x != null)
    check(x is T)
}

fun <T> g(x: T?) {
    check(x != null)
}

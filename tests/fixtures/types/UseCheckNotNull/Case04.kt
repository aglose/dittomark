package c4

fun f(x: Int?, y: Int?) {
    check(x != null) { "msg" }
    check(x !== null)
    check(null != x)
    check(x != null && y != null)
    check((x != null))
    check(x == null)
    check(value = x != null)
    check(x != null, { "m" })
    check(null != null)
}

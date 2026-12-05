package c4

fun f(x: Int?, y: Int?) {
    require(x != null) { "msg" }
    require(x !== null)
    require(null != x)
    require(x != null && y != null)
    require((x != null))
    require(x == null)
    require(value = x != null)
    require(x != null, { "m" })
    require(null != null)
}

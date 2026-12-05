package c5

fun f(x: Int?, y: Int?) {
    require(x?.plus(1) != null)
    require(x != (null))
    require(x != /* c */ null)
    require(x != y)
    require(x != 1)
    requireNotNull(x != null)
    require(if (x != null) true else false)
    require(!(x != null))
    require(x.toString() != "null")
}

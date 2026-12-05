package c5

fun f(x: Int?, y: Int?) {
    check(x?.plus(1) != null)
    check(x != (null))
    check(x != /* c */ null)
    check(x != y)
    check(x != 1)
    checkNotNull(x != null)
    check(if (x != null) true else false)
    check(!(x != null))
    check(x.toString() != "null")
}

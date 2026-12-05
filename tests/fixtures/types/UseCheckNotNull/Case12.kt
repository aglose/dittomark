package c12

fun f(x: String?, items: List<String>?) {
    check(x != null) { "x is $x" }
    check(items != null && items.isNotEmpty())
    check(items?.size != null)
    check(x?.length != null)
    check(items != null, { "none" })
}

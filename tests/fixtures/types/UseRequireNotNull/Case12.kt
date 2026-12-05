package c12

fun f(x: String?, items: List<String>?) {
    require(x != null) { "x is $x" }
    require(items != null && items.isNotEmpty())
    require(items?.size != null)
    require(x?.length != null)
    require(items != null, { "none" })
}

package c36

fun f(a: Int, items: List<String>, xs: Array<String>) {
    if (a > 0) throw IllegalArgumentException(items[0])
    if (a > 1) throw IllegalArgumentException(items.first())
    if (a > 2) throw IllegalArgumentException(xs[0])
    if (a > 3) throw IllegalArgumentException(items.joinToString())
    if (a > 4) throw IllegalArgumentException(items.size.toString())
}

package c39

fun f(a: Int) {
    if (a > 0) throw (IllegalArgumentException("paren"))
    if (a > 1) throw /* c */ IllegalArgumentException("comment")
    if (a > 2) throw IllegalArgumentException(("paren arg"))
}

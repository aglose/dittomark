package cases

// Issue 54: a modifier word where an expression must be is a name.
fun f(c: Boolean) {
    if (c) lateinit var h: String
    if (c) @Suppress("x") lateinit var a: String
    while (c) lateinit var w: String
}

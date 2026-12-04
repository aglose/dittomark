// Issue 54: a modifier word in an expression position is a name.
fun f(c: Boolean) {
    if (c) lateinit var h: String
    if (c) @Ann lateinit var a: String
    when (lateinit val s = c) {}
}

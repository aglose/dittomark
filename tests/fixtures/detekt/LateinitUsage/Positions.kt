package cases

fun ctl(c: Boolean) {
    if (c) @Suppress("x") lateinit var a: String
    if (c) private lateinit var b: String
    while (c) @Suppress("x") lateinit var d: String
    if (c) println() else @Suppress("x") lateinit var e: String
    for (i in 1..2) @Suppress("x")
        lateinit var g: String
    if (c) lateinit var h: String
    do lateinit var k: String while (c)
    when (@Suppress("x") lateinit val s = c) { else -> {} }
    val z = if (c) 1 else 2
}

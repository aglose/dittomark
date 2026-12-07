package test.pkg

fun chainWrap(a: String?, b: Boolean, c: Boolean): Int {
    val x =
        a
            ?.length
            ?: 0
    val y =
        b &&
            c
    val z =
        (
            1 +
                2
        )
    return if (y) x + z else 0
}

fun stmtWrap(): Int {
    val a = 1
    val b = 2
    return a + b
}

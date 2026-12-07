package test.pkg

fun multiExpr(x: Int): Int {
    val items =
        listOf(1, 2, 3)
            .filter { it > 1 }
            .map { it * 2 }
    val r =
        when (x) {
            1 -> 10
            else -> 20
        }
    return items.sum() + r
}

fun multiFun(): List<Int> =
    listOf(
        1,
        2,
    )

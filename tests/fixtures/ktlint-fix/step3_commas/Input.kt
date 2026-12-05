package test.pkg

fun multiParam(
    a: Int,

    b: String
): Int {
    val list = listOf(
        a,

        b.length
    )
    return list.sum()
}

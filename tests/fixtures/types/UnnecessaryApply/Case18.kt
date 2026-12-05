package c18

fun f() {
    val arguments = listOf(1,2,3)
        ?.map { it * 2 }
        ?.apply { if (true) 4 }
        ?: listOf(0)
}

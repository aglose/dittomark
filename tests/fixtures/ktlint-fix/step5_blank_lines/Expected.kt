package test.pkg

annotation class Tag

class BlankLineCases {
    val a = 1
    val b = 2

    fun afterProps(): Int {
        val x =
            listOf(1, 2, 3)
                .filter { it > 1 }
                .map { it * 2 }
        return x.sum()
    }

    fun adjacentFun(): Int {
        val v = 1
        return v
    }

    @Tag
    val annotatedProp = 3

    // leading comment
    val commentedProp = 4
}

fun whenBlankLines(x: Int): Int {
    val a =
        when (x) {
            1 -> 10
            2 -> 20
            else -> 30
        }
    val b =
        when (x) {
            1 -> {
                println(1)
                10
            }

            2 -> {
                println(2)
                20
            }

            else -> {
                println(0)
                30
            }
        }
    return a + b
}

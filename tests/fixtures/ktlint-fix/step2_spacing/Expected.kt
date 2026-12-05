package test.pkg

// bad comment
fun spaced(x: List<Int>?): String? {
    val y = x?.map { it.toString() }
    try {
        return y?.firstOrNull()
    } catch (e: Exception) {
        return null
    } finally {
        println("done")
    }
}

fun exprBody(a: Int) = a + 1

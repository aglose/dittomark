package c15

fun String.orEmpty(): List<Char> = this.toCharArray().asList()

val noList = "str".orEmpty()
val list = listOf(1, 2, 3).orEmpty()

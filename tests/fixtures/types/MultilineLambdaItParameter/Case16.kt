package c16

fun f() {
    val flat = listOf(listOf(1), listOf(2)).mapIndexed { index, it ->
        println(it)
        it + index
    }
}

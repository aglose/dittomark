package c15

fun test(x: List<Int>?) {
    val a = x ?: listOf(1)
}

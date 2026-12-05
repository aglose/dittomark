package c12

fun test(x: MutableList<Int>?) {
    val a = x ?: emptyList()
}

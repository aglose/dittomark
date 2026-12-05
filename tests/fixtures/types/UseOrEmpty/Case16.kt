package c16

fun test(x: List<Int>?) {
    val a = x ?: emptySet()
}
fun test(c: Any?) {
    val x = c ?: emptyList<Int>()
}

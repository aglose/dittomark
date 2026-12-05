package c17

fun test(x: MutableList<Int>?) {
    val a = x ?: mutableListOf()
}

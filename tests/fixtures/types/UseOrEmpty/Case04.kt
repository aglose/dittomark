package c4

fun test(x: Sequence<Int>?) {
    val a = x ?: emptySequence()
}

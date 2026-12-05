package c9

fun test(x: Sequence<Int>?) {
    val a = x ?: sequenceOf()
}

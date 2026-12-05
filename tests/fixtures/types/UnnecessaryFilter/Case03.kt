package c3

fun test(list: List<Int>): Int {
    val x = list.map { it + 1 }.filter { it > 2 }
    return x.count()
}

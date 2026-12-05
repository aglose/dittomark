package c4

fun test(list: List<Int>): Int {
    val x = list.map { it + 1 }.filter { it > 2 }
    val count = x.count()
    return count + 3
}

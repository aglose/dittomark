package c19

fun test(list: List<Int>): Int {
    val x = list.map { it + 1 }.filter { it > 2 }
    foo(x)
    val count = x.count()
    return count + 3
}
fun foo(list: List<Int>) {}

package c3
fun f(l: List<Int>, c: Collection<Int>, a: Any) {
    val x = a as MutableList<Int>
    val y = c as MutableList<Int>
    val z = l as MutableCollection<Int>
    val w = l.toMutableList()
}

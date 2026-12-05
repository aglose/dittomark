package c13

fun use() {
    val array = intArrayOf(1, 2, 3)
    for ((index, value) in array.withIndex()) {
        println(index)
        println(value)
    }
}

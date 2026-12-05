package c16

fun test() {
    val x: List<Map.Entry<Int, String>> = mapOf(1 to "a").map { it }
}

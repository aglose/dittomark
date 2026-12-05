package c19

class C {
    operator fun <T> get(key: String): List<T>? = null
}
fun test(c: C) {
    val x = c["key"] ?: emptyList<Int>()
    val y: List<Int> = c["key"] ?: emptyList()
    val z = (c["key"]) ?: emptyList<Int>()
}

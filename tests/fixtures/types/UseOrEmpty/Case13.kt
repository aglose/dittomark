package c13

class C {
    operator fun get(key: String): List<Int>? = null
}
fun test(c: C) {
    c["key"] ?: emptyList()
}

package c34

class C {
    operator fun <T> get(key: String): List<T>? = null
}
fun test(c: C) {
    c.get<Int>("key")
}

package c16

class Container<K, V> {
    operator fun get(key: K): V? = null
}
fun f() {
    val map = Container<String, String>()
    map["key"]!!
}

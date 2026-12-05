package c15

class Container<K, V> {
    fun get(key: K): V? = null
}
fun f() {
    val map = Container<String, String>()
    map.get("key")!!
}

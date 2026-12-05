package c67

class NotMap {
    fun put(k: String, v: Int): Int = 1
    fun put(k: String, v: Int, w: Int) {}
}

interface Store<K, V> {
    fun put(k: K, v: V)
}

interface Sub<K, V> : MutableMap<K, V>

fun f(n: NotMap, s: Store<String, Int>, sub: Sub<String, Int>) {
    n.put("a", 1)
    n.put("a", 1, 2)
    s.put("a", 1)
    sub.put("a", 1)
    sub.get("a")
}

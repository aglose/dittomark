package own03

class HashMap<K, V>
class MutableList<T>

fun shadowed() {
    var a = HashMap<String, Int>()
    var b: MutableList<Int> = MutableList()
    var c: kotlin.collections.MutableList<Int> = mutableListOf()
}

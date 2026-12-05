package c6

class MyMap : java.util.HashMap<String, Int>() {
    fun put(key: String, key2: String, value: Int): Int {
        return value
    }
}
fun main() {
    val map = MyMap()
    map.put("a", "b", 1)
}

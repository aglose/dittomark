package c54

interface PersistentMap<K, V> : Map<K, V> {
    fun put(key: K, value: V): PersistentMap<K, V>
}

fun handlePutResultFromLambda(result: () -> PersistentMap<Int, String>) {
    println("Result = ${result()}")
}

fun handlePutResultDirectly(result: PersistentMap<Int, String>) {
    println("Result = $result")
}

fun main(map: PersistentMap<Int, String>) {
    handlePutResultFromLambda { map.put(123, "abc") }
    handlePutResultDirectly(map.put(456, "xyz"))
}

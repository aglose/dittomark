package c37

annotation class CheckReturnValue

@CheckReturnValue
fun returnsInt() = 42

fun f() {
    val map = mutableMapOf<String, Int>()
    map["some-key"] = returnsInt()
    map.put("another-key", returnsInt())
}

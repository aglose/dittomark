package c14

fun returnsInt() = 42

fun f() {
    val map = mutableMapOf<String, Int>()
    map["some-key"] = returnsInt()
    map.put("another-key", returnsInt())
}

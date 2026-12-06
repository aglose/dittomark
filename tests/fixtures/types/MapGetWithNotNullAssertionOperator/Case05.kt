package c5

fun f() {
    val map = emptyMap<String, String>()
    map.getOrDefault("key", "")
}

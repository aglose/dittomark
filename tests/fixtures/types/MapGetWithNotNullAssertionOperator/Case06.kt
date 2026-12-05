package c6

fun f() {
    val map = emptyMap<String, String>()
    map.getOrElse("key", { "" })
}

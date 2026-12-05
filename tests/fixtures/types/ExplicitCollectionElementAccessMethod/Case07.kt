package c7

fun f(): Boolean {
    val map = mutableMapOf<String, String>()
    return map.put("key", "val") == null
}

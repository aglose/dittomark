package c13

fun g(): Map<String, String> {
    return mapOf()
}
fun f() {
    g().get("key")!!
}

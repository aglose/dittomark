package c14

fun g(): Map<String, String> {
    return mapOf()
}
fun f() {
    g()["key"]!!
}

package c14

fun f() {
    val map = mapOf<String, Int>()
    with(map) { get("a") }
}

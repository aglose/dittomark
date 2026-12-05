package c12

fun f() {
    val map = mapOf<String, String>()
    val value = listOf("1", "2").associateBy { it }.get("1")
}

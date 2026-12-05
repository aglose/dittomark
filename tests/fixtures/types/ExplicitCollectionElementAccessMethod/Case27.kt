package c27

fun f() {
    val map = java.util.HashMap<String, String>()
    val value = listOf("1", "2").associateBy { it }.get("1")
}

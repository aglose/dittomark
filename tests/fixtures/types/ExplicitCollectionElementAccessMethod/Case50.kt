package c50

class Custom {
    operator fun get(key: String, default: String = ""): String = default
}
fun f() {
    val custom = Custom()
    val value = custom.get("key", "fallback")
}

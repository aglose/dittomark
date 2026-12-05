package c32

class Custom { operator fun set(key: String, value: String) {} }
fun f() {
    val custom = Custom()
    custom.set("key", "value")
}

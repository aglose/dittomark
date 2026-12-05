package c33

class Custom { fun set(key: String, value: String) {} }
fun f() {
    val custom = Custom()
    custom.set("key", "value")
}

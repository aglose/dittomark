package c39

class C {
    operator fun get(key: String, vararg objects: Int): String = ""
}
fun test(c: C) {
    c.get("key")
}

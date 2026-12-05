package c40

class C {
    operator fun get(key: String, vararg objects: Int): String = ""
}
fun test(c: C) {
    c.get("key", 1)
}

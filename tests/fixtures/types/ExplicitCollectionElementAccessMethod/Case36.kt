package c36

class C {
    operator fun get(key: String, vararg objects: Int): String = ""
}
fun test(c: C) {
    val objects = listOf(0, 1).toIntArray()
    c.get("key", 1, *objects)
}

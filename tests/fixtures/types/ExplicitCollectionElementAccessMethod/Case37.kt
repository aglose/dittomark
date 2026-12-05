package c37

class C {
    operator fun get(vararg objects: Int): String = objects.toString()
}
fun test(c: C) {
    val objects = listOf(0, 1).toIntArray()
    c.get(*objects)
}

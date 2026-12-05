package c41

class C {
    operator fun get(vararg objects: Int): String = objects.toString()
}
fun test(c: C) {
    c.get(0)
}

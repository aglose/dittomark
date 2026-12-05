package c58

class Custom {
    operator fun get(i: Int) = 1
    operator fun get(i: Int, j: Int) = 1
    operator fun get(vararg i: Int) = 1
    operator fun set(i: Int, v: Int) {}
    fun put(k: String, v: String) {}
}

fun f(c: Custom) {
    c.get(0)
    c.get(0, 1)
    c.get(0, 1, 2)
    c.get()
    c.set(0, 1)
    c.put("a", "b")
}

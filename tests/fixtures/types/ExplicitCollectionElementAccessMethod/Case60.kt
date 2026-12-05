package c60

class Def {
    operator fun get(i: Int, j: Int = 0) = 1
    operator fun set(i: Int, j: Int = 0, v: Int = 0) {}
    operator fun get(a: String, vararg rest: Int) = 1
}

fun f(d: Def) {
    d.get(0)
    d.get(0, 1)
    d.get(0, 1, 2)
    d.set(0)
    d.set(0, 1)
    d.set(0, 1, 2)
    d.get("a")
    d.get("a", 1, 2, 3)
}

package c59

class Gen {
    operator fun <T> get(x: T): T = x
    operator fun <T> get(x: List<T>): T? = null
    operator fun <T> get(x: T?, y: String): T? = x
    operator fun <A, B> get(a: A, b: B): A = a
    operator fun <T> set(x: T, y: T) {}
    operator fun <T> set(x: T, y: String) {}
}

fun f(g: Gen, l: List<Int>) {
    g.get(1)
    g.get(l)
    g.get(1, "a")
    g.get("a", 2)
    g.set(1, 2)
    g.set(1, "a")
}

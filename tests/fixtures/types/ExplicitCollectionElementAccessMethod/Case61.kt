package c61

class Vs {
    operator fun get(vararg i: Int) = 1
    operator fun set(vararg i: Int) {}
}

fun f(v: Vs, a: IntArray) {
    v.get(1)
    v.get(1, 2)
    v.get(*a)
    v.get(*a, 1)
    v.get(i = *a)
    v.get(i = 1)
    v.set(1, 2)
    v.set(*a)
    v.set(*a, 1)
}

package c70

class Fn(val get: (Int) -> Int, val set: (Int, Int) -> Unit, val put: (String, Int) -> Unit)

fun f(fn: Fn, g: (Int) -> Int) {
    fn.get(0)
    fn.set(0, 1)
    fn.put("a", 1)
    g.invoke(1)
}

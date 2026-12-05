package o3

// detekt does not go into a function or a constructor: nothing declared inside is visited.
fun outer() {
    fun local(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    class LocalClass(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) {
        fun inLocal(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    }
    val o = object {
        fun inObject(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    }
    val anon = fun(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    val lam = { x: Int, y: Int, z: Int, a: Int, b: Int, c: Int -> x }
}

fun withDefault(a: Int = object { fun inDefault(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {} }.hashCode()) {}

class InCtorDefault(val x: Any = object { fun f(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {} })

class Holder {
    constructor(a: Int) {
        class L(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
    }
    init {
        fun inInit(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    }
    val prop = object {
        fun inProp(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    }
    val lazyProp by lazy {
        fun inLambda(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
        1
    }
    val getter: Int
        get() {
            fun inGetter(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
            return 1
        }
}

val topProp = object {
    fun inTopProp(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
}
val topLambda = {
    fun inTopLambda(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
}
val topAnon = fun(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}

package p

interface A

interface B

open class C(
    val x: Int,
)

open class D(
    val x: Int,
    val y: Int,
    val z: String,
)

class SupA : A, B, C(1)

class SupB(x: Int) : A, C(x), B {
    fun f() = 1
}

private class SupC(
    private val position: Float,
    info: Int,
) : A,
    C(info) {
    fun f() = position
}

class SupD<T : Any>(
    x: Int,
    y: T,
) : B,
    D(
        x = x,
        y = 2,
        z = "$y"
    ) {
    val g: Int = 1
}

class SupE(x: Int) : A, B, D(
    x,
    2,
    "Storage and config variables should be declared as `var` for primitives and `val` for objects.",
) {
    private enum class Kind { ONE, TWO }
}

class SupF : A, /* why */ C (3), B

class SupG :
    A,
    B,
    C(4)

class SupH : A,C(5)

class Outer {
    class Inner(val a: Int) : A, C(a) {
        fun f() = a
    }

    object Obj : A, C(6)
}

class SupI() : A, C(7), B

class SupJ : A by SupG(), C(8)

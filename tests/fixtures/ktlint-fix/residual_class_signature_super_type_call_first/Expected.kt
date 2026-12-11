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

class SupA :
    C(1),
    A,
    B

class SupB(
    x: Int,
) : C(x),
    A,
    B {
    fun f() = 1
}

private class SupC(
    private val position: Float,
    info: Int,
) : C(info),
    A {
    fun f() = position
}

class SupD<T : Any>(
    x: Int,
    y: T,
) : D(
        x = x,
        y = 2,
        z = "$y",
    ),
    B {
    val g: Int = 1
}

class SupE(
    x: Int,
) : D(
        x,
        2,
        "Storage and config variables should be declared as `var` for primitives and `val` for objects.",
    ),
    A,
    B {
    private enum class Kind { ONE, TWO }
}

class SupF :
    C(3),
    A /* why */,
    B

class SupG :
    C(4),
    A,
    B

class SupH :
    C(5),
    A

class Outer {
    class Inner(
        val a: Int,
    ) : C(a),
        A {
        fun f() = a
    }

    object Obj : A, C(6)
}

class SupI :
    C(7),
    A,
    B

class SupJ :
    C(8),
    A by SupG()

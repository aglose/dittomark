package fixture

interface I1

interface I2

open class Base(a: Int)

class A(

    val a: Int,

    val b: Int,
)

class B<

    T,

    R,
    > : Base(

    1,
), I1,

    I2 where T : Any,

    R : Any

fun <T> f(

    a: Int,
    // comment

    b: Int,
) = listOf<

    Int,
    >(

    a,

    b,
)

fun g()

    : Int = 1

fun h(
    a: Int,
    /** doc */

    b: Int,
) = a + b

class D<T>

    (val x: T)

val v = f<Int>(1, 2)

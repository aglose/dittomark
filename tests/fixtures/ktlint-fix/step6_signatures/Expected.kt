package test.pkg

interface I1

interface I2

open class Base

class Empty

class One(
    val a: Int,
) : Base(),
    I1,
    I2 {
    val x = a
}

fun multiParam(
    a: Int,
    b: String,
): Int = a + b.length

fun singleParam(a: Int): Int {
    val x = a + 1
    return x
}

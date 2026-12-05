package c42

// Calls whose type argument the compiler infers.
val noExpected = arrayOf(1, 2)
val mixed = arrayOf(1, 2L)
fun mixedTypes(i: Int, n: Number) = arrayOf(i, n)
val strings = arrayOf("a", "b")
val chars = arrayOf('a')
val expectedAny: Array<Any> = arrayOf(1)
val expectedOut: Array<out Any> = arrayOf(1)
val expectedInt: Array<Int> = arrayOf(1)
val expectedNumber: Array<Number> = emptyArray()
fun expectedResult(): Array<Number> = arrayOf(1)
fun expectedReturn(): Array<Any> {
    return arrayOf(1)
}
fun expectedReturnInt(): Array<Int> {
    return arrayOf(1)
}

fun takesAny(a: Array<Any>) = a
fun takesOut(a: Array<out Any>) = a
fun <T> takesT(a: Array<T>) = a

fun arguments() {
    takesAny(arrayOf(1))
    takesOut(arrayOf(1))
    takesT(arrayOf(1))
    println(listOf(*arrayOf(1, 2)))
    arrayOf(1).size
    arrayOf(1, 2)
    val local = arrayOf(1L)
    println(local)
}

fun withDefault(a: Array<Int> = arrayOf(1), b: Array<Any> = arrayOf(1)) {}

val lazyArray by lazy { arrayOf(1) }
val inIf = if (noExpected.isEmpty()) arrayOf(1) else arrayOf(2)

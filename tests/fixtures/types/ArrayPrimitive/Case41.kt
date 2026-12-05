package c41

// Where the type reference stands.
val functionType: (Array<Int>) -> Unit = {}
val functionTypeResult: () -> Array<Int> = { emptyArray() }
val receiverFunctionType: Array<Int>.() -> Unit = {}

val lambdaParameter = { a: Array<Int> -> a.size }

class Holder(val a: Array<Int>, b: Array<Double>) {
    var prop: Array<Long> = emptyArray()
        set(value: Array<Long>) {
            field = value
        }

    constructor(c: Array<Float>) : this(emptyArray(), emptyArray())
}

val Array<Int>.second: Int get() = this[1]

fun destructuring(p: Pair<Array<Int>, String>) {
    val (a: Array<Int>, b) = p
    for (x: Array<Int> in listOf(a)) {}
    println(b)
}

val anonymous = fun(a: Array<Int>): Array<Int> = a

fun typeArgument() = emptyList<Array<Int>>()

fun cast(x: Any) = x as Array<Int>

@Suppress("ArrayPrimitive")
fun suppressed(a: Array<Int>) {}

interface Api {
    fun abstract(a: Array<Int>): Array<Int>
}

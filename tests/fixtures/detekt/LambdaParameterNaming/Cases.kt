package cases

val a1: (String) -> Unit = { HELLO_THERE -> Unit }
val a2: (String, Int) -> Unit = { HI, HELLO_THERE -> Unit }
val a3: (String) -> Unit = { helloThere -> Unit }
val a4 = { helloThere: String -> Unit }
val a5: (String) -> Unit = { _ -> Unit }
val a6: (String) -> Unit = { Unit }
val a7: () -> Unit = { Unit }

data class Bar(val a: String, val b: String)

val a8: (Bar) -> Unit = { (HELLO_THERE) -> Unit }
val a9: (Bar) -> Unit = { (HI, HELLO_THERE) -> Unit }
val a10: (Bar) -> Unit = { (a, b) -> Unit }
val a11: (Bar) -> Unit = { (a: String, b) -> Unit }
val a12: (Bar) -> Unit = { (_, b) -> Unit }

data class C(val _invalid: String)

fun f(_invalid: String) = Unit

// Beyond the Spec.
val b1 = { `back tick`: Int -> Unit }
val b2 = { `ok`: Int -> Unit }
val b3 = { snake_case: Int, Upper: Int, a1B2: Int, _x: Int, x_: Int, __: Int, a: Int -> Unit }
val b4: (Bar, Int) -> Unit = { (A, _), B -> Unit }
val b5 = { ünï: Int -> Unit }
val b6 = { über: Int -> Unit }
val b7: (Pair<Int, Int>) -> Unit = { (Left, right): Pair<Int, Int> -> Unit }
val b8: (Bar) -> Unit = { (`_`, `b`) -> Unit }
val b9: (Int) -> Unit = { `_` -> Unit }

fun g() {
    listOf(1).forEach { IT -> println(IT) }
    listOf(1 to 2).map { (First, second) -> First + second }
    val anon = fun(NotLambda: Int) = NotLambda
    listOf(1).map { outer -> listOf(2).map { Inner -> outer + Inner } }
    listOf(1).map(fun(Value: Int): Int { return Value })
    run {
        listOf(1).forEach { Deep ->
            println(Deep)
        }
    }
    for (Loop in listOf(1)) println(Loop)
    try { } catch (Ex: Exception) { }
}

class K {
    val handler: (Int, Int) -> Int = { First,
        Second ->
        First + Second
    }

    fun h(block: (Int) -> Unit = { Default -> println(Default) }) = block(1)

    @Suppress("LambdaParameterNaming")
    fun suppressed() {
        listOf(1).forEach { IT -> println(IT) }
    }

    fun annotated() {
        listOf(1).forEach { @Suppress("LambdaParameterNaming") IT -> println(IT) }
        listOf(1).forEach { @Suppress("UNUSED") IT2 -> println(IT2) }
        // An annotation anywhere in the list: the compiler does not read it as parameters.
        val later = { a, @Suppress("UNUSED") B -> a }
        val typed = { @Suppress("UNUSED") A: Int, D -> A }
        val plain = { F, G -> F }
    }
}

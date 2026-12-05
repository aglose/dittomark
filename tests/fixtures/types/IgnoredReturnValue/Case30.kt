package parameter

annotation class CheckReturnValue

@CheckReturnValue
fun returnsInt() = 42

fun f() {
    println(message = returnsInt())
}

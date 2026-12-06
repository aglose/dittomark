package comparison

annotation class CheckReturnValue

@CheckReturnValue
fun returnsInt() = 42

fun f() {
    if (42 == returnsInt()) {}
}

package comparison

annotation class CheckReturnValue

@CheckReturnValue
fun returnsBoolean() = true

fun f() {
    if (returnsBoolean()) {}
}

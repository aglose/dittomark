package block

annotation class CheckReturnValue

@CheckReturnValue
fun returnsInt() = 42

val result = if (true) {
    1
} else {
    returnsInt()
    2
}

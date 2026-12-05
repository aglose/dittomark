package block

annotation class CheckReturnValue

@CheckReturnValue
fun returnsInt() = 42

fun test() {
    if (true) {
        1
    } else {
        returnsInt()
        2
    }.plus(1)
}

package block

annotation class CheckReturnValue

@CheckReturnValue
fun returnsInt() = 42

fun test() {
    if (true) {
        println("hello")
    } else {
        returnsInt()
    }
}

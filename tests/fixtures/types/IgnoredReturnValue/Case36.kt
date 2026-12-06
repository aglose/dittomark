package callchain

annotation class CheckReturnValue

@CheckReturnValue
fun String.listOfChecked() = listOf(this)
fun List<String>.print() { println(this) }

fun foo() : Int {
    val hello = "world "
    hello.uppercase()
        .trim()
        .listOfChecked()
        .print()
    return 42
}

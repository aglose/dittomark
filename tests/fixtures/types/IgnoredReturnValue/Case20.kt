package noreturn

annotation class CheckReturnValue

@CheckReturnValue
fun String.listOfChecked() = listOf(this)

fun foo() : Int {
    val hello = "world "
    hello.uppercase()
        .trim()
        .listOfChecked()
    return 42
}

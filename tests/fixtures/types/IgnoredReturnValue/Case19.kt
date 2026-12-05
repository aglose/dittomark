package noreturn

annotation class CheckReturnValue

@CheckReturnValue
fun String.listOfChecked() = listOf(this)

fun foo() : Int {
    val hello = "world "
    hello.uppercase()
        .trim()
        .listOfChecked()
        .isEmpty()
        .not()
    return 42
}

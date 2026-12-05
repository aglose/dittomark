package noreturn

annotation class CheckReturnValue

@CheckReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    listOfChecked("hello")
    return 42
}

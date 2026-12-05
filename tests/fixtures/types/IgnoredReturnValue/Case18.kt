package noreturn

annotation class CheckReturnValue

@CheckReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    listOfChecked("hello").isEmpty().not()
    return 42
}

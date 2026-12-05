package special

annotation class CheckReturnValue

@CheckReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() {
    listOfChecked("hello");println("foo")
}

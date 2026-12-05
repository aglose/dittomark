package special

annotation class CheckReturnValue

@CheckReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    /* foo */listOfChecked("hello")//foo
    return 42
}

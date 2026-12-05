package special

annotation class CheckReturnValue

@CheckReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    println("foo");listOfChecked("hello")
    return 42
}

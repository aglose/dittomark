package c52

annotation class CanIgnoreReturnValue

@CanIgnoreReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    listOfChecked("hello")
    return 42
}

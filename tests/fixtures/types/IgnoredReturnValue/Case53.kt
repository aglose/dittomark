package c53

annotation class CustomIgnoreReturn

@CustomIgnoreReturn
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    listOfChecked("hello")
    return 42
}

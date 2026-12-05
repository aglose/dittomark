package specialize

annotation class CheckReturnValue

@CheckReturnValue
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    var x: List<String>
    x = listOfChecked("hello")
    return 42
}

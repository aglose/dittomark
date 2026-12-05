package c38

annotation class CheckReturnValue

@CheckReturnValue
class Assertions {
    fun listOfChecked(value: String) = listOf(value)
}

fun main() {
    Assertions().listOfChecked("hello")
}

package c39

annotation class CheckReturnValue

@CheckReturnValue
object Assertions {
    fun listOfChecked(value: String) = listOf(value)
}

fun main() {
    Assertions.listOfChecked("hello")
}

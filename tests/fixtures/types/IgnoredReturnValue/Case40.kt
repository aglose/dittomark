package c40

annotation class CheckReturnValue
annotation class CanIgnoreReturnValue

@CheckReturnValue
class Assertions {
    @CanIgnoreReturnValue
    fun listOfChecked(value: String) = listOf(value)
}

fun main() {
    Assertions().listOfChecked("hello")
}

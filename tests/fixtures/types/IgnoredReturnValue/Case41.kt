package c41

annotation class CheckReturnValue

@CheckReturnValue
class Parent {
    class Child {
        fun listOfChecked(value: String) = listOf(value)
    }
}

fun main() {
    Parent.Child().listOfChecked("hello")
}

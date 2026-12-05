package test

annotation class CheckReturnValue

@CheckReturnValue
@Deprecated("Yes")
fun listA() = listOf("hello")

fun foo() {
    var x: List<String>
    x = listA()
}

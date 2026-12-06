package c54

annotation class CustomIgnoreReturn

@CustomIgnoreReturn
object Foo {
    fun listOfChecked(value: String) = listOf(value)
}

fun foo() : Int {
    Foo.listOfChecked("hello")
    return 42
}

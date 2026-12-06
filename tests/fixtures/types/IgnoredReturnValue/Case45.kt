package config
annotation class CustomReturn

@CustomReturn
fun listOfChecked(value: String) = listOf(value)

fun foo() : Int {
    listOfChecked("hello")
    return 42
}

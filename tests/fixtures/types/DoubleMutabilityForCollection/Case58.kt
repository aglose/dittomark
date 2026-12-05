package c58

data class MutableState<T>(var state: T)
fun <T> mutableStateOf(value: T): MutableState<T> = MutableState(value)
fun <T> remember(calculation: () -> T): T = calculation()
class MyClass {
    var myState = remember { mutableStateOf("foo") }
}

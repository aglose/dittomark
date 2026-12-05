package c57

data class MutableState<T>(var state: T)
fun <T> mutableStateOf(value: T): MutableState<T> = MutableState(value)
class MyClass {
    var myState = mutableStateOf("foo")
}

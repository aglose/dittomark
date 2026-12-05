package c11

data class MutableState<T>(var state: T)
fun <T> mutableStateOf(value: T): MutableState<T> = MutableState(value)
fun main() {
    var myState = mutableStateOf("foo")
}

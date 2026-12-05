package c34

data class MutableState<T>(var state: T)
fun <T> mutableStateOf(value: T): MutableState<T> = MutableState(value)
var myState = mutableStateOf("foo")

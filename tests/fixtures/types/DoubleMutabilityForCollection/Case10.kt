package c10

data class MutableState<T>(var state: T)
fun main() {
    var myState = MutableState("foo")
}

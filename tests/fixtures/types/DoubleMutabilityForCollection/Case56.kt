package c56

data class MutableState<T>(var state: T)
class MyClass {
    var myState = MutableState("foo")
}

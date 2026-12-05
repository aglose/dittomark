package c33

data class MutableState<T>(var state: T)
var myState = MutableState("foo")

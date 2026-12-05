package c70

data class MutableState<T>(var state: T)
fun <T> mutableStateOf(value: T): MutableState<T> = MutableState(value)
fun <T> remember(calculation: () -> T): T = calculation()
inline operator fun <T> MutableState<T>.getValue(thisObj: Any?, property: kotlin.reflect.KProperty<*>): T = state
inline operator fun <T> MutableState<T>.setValue(thisObj: Any?, property: kotlin.reflect.KProperty<*>, value: T) {
    this.state = value
}
class MyClass {
    var myState by remember { mutableStateOf("foo") }
}

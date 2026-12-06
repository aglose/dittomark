package c51

import kotlinx.coroutines.flow.MutableStateFlow

fun flowOfChecked(value: String) = MutableStateFlow(value)

fun foo() : Int {
    flowOfChecked("hello")
    return 42
}

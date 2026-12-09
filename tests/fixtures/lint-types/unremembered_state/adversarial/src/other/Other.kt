package other

import androidx.compose.runtime.State

fun mutableStateOf(x: Int): Int = x

fun derivedStateOf(x: () -> Int): Int = x()

open class OtherState : State<Int> {
    override val value: Int = 0
}

class State2

typealias AliasOfState<T> = State<T>

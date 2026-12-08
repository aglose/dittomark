package test.pkg

import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableIntStateOf
import kotlinx.coroutines.flow.MutableStateFlow

class IntState(var value: Int)

class Box {
    var value: Int = 0
}

interface Holder {
    val value: Int
}

class Delegating(private val s: MutableIntState) : Holder {
    override val value: Int get() = s.intValue
}

fun others(a: IntState, b: Box, c: Holder, d: Lazy<Int>, e: MutableStateFlow<Int>) {
    a.value = 1
    println(a.value)
    b.value = 2
    println(b.value)
    println(c.value)
    println(d.value)
    e.value = 3
    println(e.value)
    val f: State<Int> = derivedStateOf { 1 }
    println(f.value)
}

fun locals(value: Int, s: MutableIntState) {
    println(value)
    val r = Result.success(1)
    println(r.getOrNull())
    s.intValue = value
    println(mutableIntStateOf(value).intValue)
}

fun compoundOnly(s: MutableIntState) {
    s.value += 1
    s.value -= 1
    s.value %= 3
}

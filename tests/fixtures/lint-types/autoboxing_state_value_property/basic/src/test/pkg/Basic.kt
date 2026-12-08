package test.pkg

import androidx.compose.runtime.DoubleState
import androidx.compose.runtime.FloatState
import androidx.compose.runtime.IntState
import androidx.compose.runtime.LongState
import androidx.compose.runtime.MutableDoubleState
import androidx.compose.runtime.MutableFloatState
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableLongState
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

fun reads(i: IntState, l: LongState, f: FloatState, d: DoubleState) {
    println(i.value)
    println(l.value)
    println(f.value)
    println(d.value)
    println(i.intValue)
}

fun writes(i: MutableIntState, l: MutableLongState, f: MutableFloatState, d: MutableDoubleState) {
    i.value = 1
    l.value = 2L
    f.value = 3f
    d.value = 4.0
    println(i.value)
    println(l.value)
    println(f.value)
    println(d.value)
    i.intValue = 5
}

fun compound(i: MutableIntState) {
    i.value += 1
    i.value++
    ++i.value
    i.value--
    i.value *= 2
}

fun generic(s: State<Int>, m: MutableState<Int>, i: MutableIntState) {
    println(s.value)
    m.value = 3
    val asState: State<Int> = i
    println(asState.value)
    val asMutable: MutableState<Int> = i
    asMutable.value = 1
}

fun created() {
    val s = mutableIntStateOf(0)
    s.value = 1
    println(mutableIntStateOf(2).value)
    val t = mutableStateOf(1)
    t.value = 2
}

fun implicit(i: MutableIntState) {
    with(i) {
        println(value)
        value = 3
    }
    i.run { println(this.value) }
    i.apply { value++ }
}

fun nullable(i: MutableIntState?) {
    println(i?.value)
    i?.value = 3
    println(i!!.value)
}

fun references(i: MutableIntState) {
    val r = i::value
    println(r)
    val q = IntState::value
    println(q)
}

fun delegated(i: MutableIntState) {
    var x by i
    x = 3
    println(x)
}

fun expressions(i: MutableIntState, j: IntState) {
    val sum = i.value + j.value
    println(sum)
    println("${i.value}")
    if (j.value > 3) println(j.value.toString())
    listOf(j).map { it.value }
    (i).value = 2
}

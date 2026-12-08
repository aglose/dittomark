package test.pkg

import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableLongState

fun parens(i: MutableIntState) {
    (i.value) = 2
    (i.value)++
    i.value = (i.value)
    ((i).value)--
}

fun labels(i: MutableIntState) {
    with(i) {
        this@with.value = 1
        println(this@with.value)
    }
}

class Sub : MutableLongState {
    override var longValue: Long = 0L
    override var value: Long
        get() = super.value
        set(v) {
            super.value = v
        }
}

fun named(i: MutableIntState) {
    listOf(1).forEach { value -> println(value + i.value) }
}

fun chains(a: List<MutableIntState>) {
    a.first().value = 1
    println(a[0].value)
    a[0].value++
    println(a.firstOrNull()?.value ?: 0)
}

fun conditions(i: MutableIntState) {
    when (i.value) {
        1 -> i.value = 2
        else -> println(i.value)
    }
    val x = if (i.value > 0) i.value else -i.value
    println(x)
}

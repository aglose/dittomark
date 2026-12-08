package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.IntState
import androidx.compose.runtime.MutableFloatState
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.State
import androidx.compose.runtime.MutableIntState as MIS

class Inherits : MutableIntState {
    override var intValue: Int = 0

    fun own() {
        println(value)
        value = 2
        println(this.value)
    }
}

class Overrides : MutableIntState {
    override var intValue: Int = 0
    override var value: Int
        get() = intValue
        set(v) {
            intValue = v
        }

    fun own() {
        println(value)
        value = 2
    }
}

interface MyFloatState : MutableFloatState

object Holder : IntState {
    override val intValue: Int get() = 1
}

typealias Counter = MutableIntState

fun users(a: Inherits, b: Overrides, c: MyFloatState, d: Counter, e: MIS) {
    println(a.value)
    a.value = 1
    println(b.value)
    b.value = 1
    println(c.value)
    c.value = 1f
    println(d.value)
    println(e.value)
    println(Holder.value)
}

fun <T : IntState> bounded(t: T) {
    println(t.value)
}

fun casts(s: State<Int>) {
    println((s as IntState).value)
    if (s is IntState) {
        println(s.value)
    }
}

fun compound(i: MutableIntState) {
    i.value -= 1
    i.value /= 2
    i.value = i.value + 1
    i.value.also { println(it) }
    i.value.let { println(it) }
}

fun shadowed(i: MutableIntState) {
    with(i) {
        val value = 3
        println(value)
    }
    val value = 1
    println(value)
}

@Suppress("AutoboxingStateValueProperty")
fun suppressed(i: MutableIntState) {
    println(i.value)
}

@SuppressLint("AutoboxingStateValueProperty")
fun suppressedLint(i: MutableIntState) {
    println(i.value)
}

fun noinspection(i: MutableIntState) {
    //noinspection AutoboxingStateValueProperty
    println(i.value)
}

fun anonymous() {
    val o = object : MutableIntState {
        override var intValue: Int = 0
    }
    println(o.value)
    o.value = 4
}

fun lambdas(i: MutableIntState) {
    val f = { i.value }
    println(f())
    run { i.value = 5 }
    fun local() = i.value
    println(local())
}

val MutableIntState.doubled: Int get() = value * 2

var MutableIntState.prop: Int
    get() = this.value
    set(v) {
        value = v
    }

class WithProp(private val s: MutableIntState) {
    val current get() = s.value
    var settable: Int
        get() = s.value
        set(v) {
            s.value = v
        }
}

fun safe(i: MutableIntState?) {
    i?.value?.let { println(it) }
    i?.value++
}

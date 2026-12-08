package test.pkg

import androidx.compose.runtime.IntState
import androidx.compose.runtime.LongState
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableState

// A `var value` over IntState's `val value`: only the getter overrides an annotated accessor.
class VarOverVal : IntState {
    override val intValue: Int get() = 1
    override var value: Int = 0

    fun own() {
        value = 3
        println(value)
        value++
    }
}

// A project interface that overrides `value` again.
interface Again : MutableIntState {
    override var value: Int
}

open class Base : LongState {
    override val longValue: Long get() = 1L
}

class Derived : Base()

// Implements MutableState<Int> and IntState: `value` overrides both.
class Both : MutableState<Int>, IntState {
    override val intValue: Int get() = 1
    override var value: Int = 0
    override fun component1(): Int = value
    override fun component2(): (Int) -> Unit = { value = it }
}

fun use(v: VarOverVal, a: Again, d: Derived, b: Both) {
    v.value = 1
    println(v.value)
    v.value++
    a.value = 2
    println(a.value)
    println(d.value)
    b.value = 3
    println(b.value)
}

fun implicitCompound(i: MutableIntState) {
    with(i) {
        value += 2
        println("$value and ${value}")
    }
}

fun receiverLambda(block: MutableIntState.() -> Unit) = block

val r = receiverLambda { value = 1 }

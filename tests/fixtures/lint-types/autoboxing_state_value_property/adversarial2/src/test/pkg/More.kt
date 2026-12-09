package test.pkg

import androidx.compose.runtime.IntState
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableFloatState
import androidx.compose.runtime.mutableIntStateOf

// 1: enum class with a companion that is a state, and an entry named `value`
enum class E {
    value, other;

    companion object : IntState {
        override val intValue: Int get() = 1
    }
}

enum class F {
    A;

    companion object : IntState {
        override val intValue: Int get() = 1
    }
}

fun enums() {
    println(E.value)
    println(F.value)
    println(F.Companion.value)
}

// 2: smart casts
fun smart(s: Any, t: Any?) {
    if (s is MutableIntState) {
        s.value = 1
        println(s.value)
    }
    when (t) {
        is IntState -> println(t.value)
        else -> {}
    }
    println((t as? IntState)?.value)
}

// 3: project interface overriding the property with a getter
interface P : IntState {
    override val value: Int get() = intValue
}

class PImpl : P {
    override val intValue: Int = 3
}

fun projectInterface(p: P, q: PImpl) {
    println(p.value)
    println(q.value)
}

// 4: super with a type qualifier
class Sup : MutableIntState {
    override var intValue: Int = 0
    override var value: Int
        get() = super<MutableIntState>.value
        set(v) {
            super<MutableIntState>.value = v
        }
}

// 5: a local class shadowing the imported name
fun localClass() {
    class MutableIntState {
        var value = 0
    }
    val s = MutableIntState()
    s.value = 1
    println(s.value)
}

// 6: a type parameter shadowing the imported name
fun <MutableIntState> typeParam(x: MutableIntState) {
    println(x.toString())
}

// 7: interface delegation
class Deleg(s: MutableIntState) : MutableIntState by s

fun delegation(d: Deleg) {
    d.value = 1
    println(d.value)
}

// 8: extension properties named `value` on other types
val String.value: Int get() = length
var StringBuilder.value: Int
    get() = length
    set(v) { setLength(v) }

fun extensions(sb: StringBuilder) {
    println("x".value)
    sb.value = 2
}

// 9: chains through data classes and pairs
data class Two(val a: MutableIntState, val b: MutableFloatState)

fun chains(two: Two, p: Pair<IntState, Int>) {
    println(two.a.value + two.b.value)
    two.b.value = 1f
    println(p.first.value)
}

/**
 * KDoc mentions [IntState.value] and [MutableIntState.value].
 */
fun kdoc(xs: List<IntState>) {
    println(xs.map(IntState::value))
    println(xs.map { it.value })
}

// 10: writes inside expressions, annotated assignments
fun exprWrites(s: MutableIntState) {
    val x = s.value++
    val y = ++s.value
    println(x + y)
    @Suppress("AutoboxingStateValueProperty")
    s.value = 2
    @Suppress("AutoboxingStateValueProperty")
    println(s.value)
}

// 11: recursion through a getter with the same name in a subclass
open class Base : MutableIntState {
    override var intValue: Int = 0
}

class Derived : Base() {
    val mine: Int get() = value
    fun set() {
        value = 3
    }
}

// 12: a project class with an unrelated `value` and a runtime-typed member
class Mixed {
    val value: Int = 0
    val s = mutableIntStateOf(0)

    fun f() {
        println(value)
        println(this.value)
        println(s.value)
        s.value = value
    }
}

// 13: generic function receivers
fun <T : MutableIntState> T.bump(): T {
    value = 1
    return this
}

fun <T> withState(t: T) where T : IntState, T : Comparable<T> {
    println(t.value)
}

// 14: delegation through implicit receivers, subclasses and other delegated interfaces
class Deleg2(s: MutableIntState) : MutableIntState by s {
    fun f() {
        println(value)
        value = 2
    }
}

fun Deleg.ext() = value

fun withDeleg(d: Deleg) = with(d) { value }

open class OpenDeleg(s: MutableIntState) : MutableIntState by s

class SubDeleg(s: MutableIntState) : OpenDeleg(s) {
    fun g() = value
}

fun subDeleg(d: SubDeleg) = d.value

class Mix(l: List<Int>) : MutableIntState, List<Int> by l {
    override var intValue: Int = 0
    fun f() = value
}

fun mix(m: Mix) = m.value

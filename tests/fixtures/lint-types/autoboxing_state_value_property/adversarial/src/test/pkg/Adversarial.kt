package test.pkg

import androidx.compose.runtime.*
import androidx.compose.runtime.MutableFloatState as Mfs
import other.pkg.MutableIntState
import other.pkg.Obj
import other.pkg.WithCompanion

// 1: explicit import of a same-named project class wins over the star import
fun shadowedType(s: MutableIntState) {
    s.value = 1
    println(s.value)
    s.value++
}

// 2: fully-qualified runtime type
fun qualified(s: androidx.compose.runtime.MutableIntState) {
    s.value = 1
    println(s.value)
}

// 3: aliased import
fun aliased(s: Mfs) {
    s.value = 1f
    println(s.value)
}

// 4: string templates
fun templates(s: androidx.compose.runtime.MutableLongState) {
    println("${s.value}")
    with(s) {
        println("$value")
    }
}

// 5: not-null assertion, elvis receiver, safe assignment
fun nullables(a: IntState?, b: androidx.compose.runtime.MutableIntState?, c: androidx.compose.runtime.MutableIntState) {
    println(a!!.value)
    println((b ?: c).value)
    b?.value = 3
}

// 6: apply / also / implicit receivers
fun scopes() {
    val s = mutableIntStateOf(0).apply { value = 3 }
    s.also { it.value = 4 }
    s.run { println(value) }
}

// 7: extension function receivers
fun androidx.compose.runtime.MutableDoubleState.ext(): Double {
    value = 2.0
    return value + this.value
}

// 8: inline/crossinline/noinline lambdas, anonymous functions, local functions
inline fun runIt(crossinline f: () -> Unit, noinline g: () -> Unit) {
    f(); g()
}

fun lambdas(s: FloatState) {
    runIt({ println(s.value) }, { println(s.value) })
    val anon = fun(): Float { return s.value }
    fun local(): Float = s.value
    println(anon() + local())
}

// 9: object and companion receivers from another file
fun objects() {
    println(Obj.value)
    println(WithCompanion.value)
    WithCompanion.value = 2
    println(WithCompanion.Companion.value)
}

// 10: generic holders
class Holder<T : androidx.compose.runtime.MutableIntState>(val t: T)

fun generics(h: Holder<androidx.compose.runtime.MutableIntState>, l: List<LongState>, m: Map<String, DoubleState>) {
    println(h.t.value)
    println(l.first().value)
    println(m["a"]?.value)
}

// 11: typealias chain
typealias A1 = androidx.compose.runtime.MutableIntState
typealias A2 = A1

fun aliases(a: A2) {
    a.value = 5
    println(a.value)
}

// 12: State<Int> declared type: not annotated
fun stateTyped() {
    val s: State<Int> = mutableIntStateOf(1)
    println(s.value)
    val m: MutableState<Int> = mutableStateOf(1)
    m.value = 2
}

// 13: delegates, callable references, named arguments
fun refs(s: androidx.compose.runtime.MutableIntState) {
    var d by s
    d = 2
    println(d)
    val r = s::value
    println(r.get())
    takes(value = s.intValue)
}

fun takes(value: Int) = value

// 14: unresolved receiver (missing library) and unknown types
fun unresolved(x: com.missing.Thing) {
    println(x.value)
    x.value = 1
}

// 15: property getters / setters and initializers
class Props(private val s: androidx.compose.runtime.MutableIntState) {
    val a = s.value
    var b: Int = 0
        get() = s.value
        set(v) {
            field = v
            s.value = v
        }
}

// 16: indexing, unary operators, comparisons
fun ops(s: androidx.compose.runtime.MutableIntState, arr: IntArray) {
    arr[s.value] = 1
    println(-s.value)
    println(s.value == 1)
    println(s.value in 0..3)
    s.value *= 2
    s.value %= 2
    --s.value
}

// 17: suppressions on a class and on the file-level property
@Suppress("AutoboxingStateValueProperty")
class Quiet(val s: IntState) {
    val v = s.value
}

@Suppress("all")
fun quietAll(s: IntState) = s.value

// 18: inner classes reading the outer's inherited value
class Outer : androidx.compose.runtime.MutableIntState {
    override var intValue: Int = 0

    inner class Inner {
        fun f() = value
        fun g() { this@Outer.value = 1 }
    }
}

// 19: overload ambiguity: a top-level function named value
fun value(): Int = 0

fun calls(s: IntState) {
    println(value())
    println(s.value.toString())
}

// 20: parenthesized compound, parenthesized receiver, self-assignment
fun weird(s: androidx.compose.runtime.MutableIntState) {
    (s.value) += 1
    (s).value = 2
    s.value.inc()
    s.value = s.value
}

// 21: a local variable typed by inference from a runtime factory
fun inferred() {
    val s = mutableFloatStateOf(1f)
    s.value = 2f
    val t = derivedStateOf { 1 }
    println(t.value)
    val l = mutableLongStateOf(1L)
    println(l.value)
}

// 22: shadowing value by a lambda parameter / destructuring inside an implementor
class Impl : androidx.compose.runtime.MutableIntState {
    override var intValue: Int = 0

    fun f(xs: List<Pair<Int, Int>>) {
        xs.forEach { (value, _) -> println(value) }
        xs.forEach { value -> println(value) }
        val (value, other) = xs.first()
        println(value + other)
    }
}

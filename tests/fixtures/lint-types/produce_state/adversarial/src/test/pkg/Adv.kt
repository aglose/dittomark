@file:Suppress("UNUSED_VARIABLE")

package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.MutableState as MS2
import kotlinx.coroutines.flow.Flow

var value = 0

typealias MSA = MutableState<Int>
typealias Producer = suspend ProduceStateScope<Int>.() -> Unit

fun aliased(s: MSA) {}
fun imported(s: MS2<Int>) {}
fun over(x: Any) {}
fun over(s: ProduceStateScope<Int>) {}
fun overM(x: Any?) {}
fun overM(s: MutableState<Int>) {}
fun defaulted(x: Int = 0, s: MutableState<Int>? = null) {}
fun withVararg(vararg s: MutableState<Int>) {}
fun listOfScopes(s: List<ProduceStateScope<Int>>) {}
fun arrayOfMs(s: Array<MutableState<Int>>) {}
fun starScope(s: ProduceStateScope<*>) {}
fun outScope(s: ProduceStateScope<out Int>) {}
inline fun inl(s: ProduceStateScope<Int>, block: () -> Unit) { block() }
inline fun <reified T : ProduceStateScope<*>> reified(t: T) {}
fun fnType(f: (ProduceStateScope<Int>) -> Unit) {}
suspend fun suspending(s: ProduceStateScope<Int>) {}

class H {
    fun take(x: Int) {}
}
fun H.take(s: ProduceStateScope<Int>) {}

class Outer {
    var value = 0

    @Composable
    fun Content() {
        val a = produceState(0) { value = 1 }
        val b = produceState(0) { this@Outer.value = 1 }
        val c = produceState(0) { value++ }
    }
}

@Composable
fun TopLevelShadow() {
    val a = produceState(0) { value = 1 }
    val b = produceState(0) { test.pkg.value = 1 }
}

@Composable
fun LocalShadow() {
    var value = 0
    val a = produceState(0) { value = 1 }
}

@Composable
fun Calls(h: H, ms: MutableState<Int>, flow: Flow<Int>) {
    val a = produceState(0) { aliased(ms) }
    val b = produceState(0) { imported(ms) }
    val c = produceState(0) { over(this) }
    val d = produceState(0) { over(this as Any) }
    val e = produceState(0) { overM(ms) }
    val f = produceState(0) { overM(1) }
    val g = produceState(0) { defaulted() }
    val i = produceState(0) { withVararg() }
    val j = produceState(0) { listOfScopes(emptyList()) }
    val k = produceState(0) { arrayOfMs(emptyArray()) }
    val l = produceState(0) { starScope(this) }
    val m = produceState(0) { outScope(this) }
    val n = produceState(0) { inl(this) { } }
    val o = produceState(0) { reified(this) }
    val p = produceState(0) { fnType { } }
    val q = produceState(0) { suspending(this) }
    val r = produceState(0) { h.take(this) }
    val s = produceState(0) { h.take(1) }
    val t = produceState(0) { fun over(x: Any) {}; over(this) }
    val u = produceState(0) { fun over(s: MutableState<Int>) {}; over(ms) }
    val v = produceState(0, producer = fun ProduceStateScope<Int>.() { value = 1 })
    val w = produceState(0, producer = fun ProduceStateScope<Int>.() { })
    val x = produceState<Int>(0) { }
    val y = produceState(
        0
    ) {
    }
    val z = produceState(0) { val p: Producer = {}; }
}

@Composable
fun Assignments(ms: MutableState<Int>?, arr: Array<MutableState<Int>>, list: List<MutableState<Int>>) {
    val a = produceState(0) { arr[0].value = 1 }
    val b = produceState(0) { list.first().value = 1 }
    val c = produceState(0) { (ms!!).value = 1 }
    val d = produceState(0) { ms?.value = 1 }
    val e = produceState(0) { value *= 2 }
    val f = produceState(0) { this.value++ }
    val g = produceState(0) { arr[0].value-- }
    val h = produceState(0) { val s = mutableStateOf(0) as State<Int> }
    val i = produceState(0) { mutableStateOf(1).also { it.value = 3 } }
    val j = produceState(0) { val v = value }
    val k = produceState(0) { println(value) }
    val l = produceState(0) { anotherFile(this) }
    val m = produceState(0) { anotherFileMs(ms) }
}

@Composable
fun Suppressions() {
    @Suppress("ProduceStateDoesNotAssignValue")
    val a = produceState(0) { }
    val b = @Suppress("ProduceStateDoesNotAssignValue") produceState(0) { }
    @Suppress("all")
    val c = produceState(0) { }
    @Suppress("producestatedoesnotassignvalue")
    val d = produceState(0) { }
    val e = produceState(0) { } //noinspection ProduceStateDoesNotAssignValue
    @SuppressWarnings("ProduceStateDoesNotAssignValue")
    val f = produceState(0) { }
}

@Suppress("ProduceStateDoesNotAssignValue")
class SuppressedClass {
    @Composable
    fun C() { val a = produceState(0) { } }
}

@Composable
fun Lambdas() {
    val a = produceState(0) {
        run inner@{ return@inner }
    }
    val b = produceState(0) {
        val f: () -> Unit = { value = 5 }
    }
    val c = produceState(0) {
        listOf(1).map(fun(it: Int) = it + 1)
    }
    val d = produceState(0) produce@{
        this@produce.value = 1
    }
    val e = produceState(0) produce@{
        return@produce
    }
}

package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.snapshots.SnapshotMutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import kotlinx.coroutines.launch

class Holder { var value = 0 }

class MyState : MutableState<Int> {
    override var value: Int = 0
    override fun component1(): Int = value
    override fun component2(): (Int) -> Unit = { value = it }
}

class ReadOnly : State<Int> {
    override var value: Int = 0
}

class Box(val s: MutableState<Int>)
class ScopeBox(val s: ProduceStateScope<Int>)
open class Base(s: ProduceStateScope<Int>)
open class PlainBase(x: Int)

class Generic<T : ProduceStateScope<Int>> { fun take(t: T) {} }
class Unbounded<T> { fun take(t: T) {} }

fun snapshot(s: SnapshotMutableState<Int>?) {}
fun <T> whereBounded(t: T) where T : ProduceStateScope<Int> {}

@Composable
fun Producers(p: suspend ProduceStateScope<Int>.() -> Unit, cb: (ProduceStateScope<Int>) -> Unit) {
    val a = produceState(0, producer = p)
    val b = produceState(producer = { }, initialValue = 0)
    val c = test.other.produceState(0) { }
    val d = produceState(0) { cb(this) }
    val e = produceState(0) { Holder().value = 1 }
    val f = produceState(0) { MyState().value = 1 }
    val g = produceState(0) { ReadOnly().value = 1 }
    val h = produceState(0) { Box(mutableStateOf(0)) }
    val i = produceState(0) { ScopeBox(this) }
    val j = produceState(0) { object : Base(this) {} }
    val k = produceState(0) { object : PlainBase(1) {} }
    val l = produceState(0) { snapshot(null) }
    val m = produceState(0) { whereBounded(this) }
    val n = produceState(0) { Generic<ProduceStateScope<Int>>().take(this) }
    val o = produceState(0) { Unbounded<ProduceStateScope<Int>>().take(this) }
    val q = produceState(0) { mutableListOf<ProduceStateScope<Int>>().add(this) }
    val r = produceState(0) { Holder().value++ }
    val s = produceState(0) { var value = 0; value -= 1 }
    val t = produceState(0) { this@produceState.value = 1 }
    val u = produceState(0) { val (x, y) = mutableStateOf(0) }
    val v = produceState(0) { var x by mutableStateOf(0); x = 1 }
    val w = produceState(0) { var value by mutableStateOf(0); value = 1 }
    val x = produceState(0) { fun local() { value = 1 } }
    val y = produceState(0) { val o = object { fun f() { value = 2 } } }
    val z = produceState(0) { unresolved(this) }
}

@Composable
fun Nullable(st: MutableState<Int>?, ms: MyState) {
    val a = produceState(0) { st?.value = 1 }
    val b = produceState(0) { ms.value = 1 }
    val c = produceState(0) { (this as MutableState<Int>).value = 1 }
    val d = produceState(0) { launch { launch { value = 1 } } }
    val e = produceState(0) { st!!.value += 1 }
}

fun NotComposable() {
    val a = produceState(0) { }
}

@Suppress("ProduceStateDoesNotAssignValue")
@Composable
fun Suppressed() {
    val a = produceState(0) { }
}

@SuppressLint("ProduceStateDoesNotAssignValue")
@Composable
fun Suppressed2() {
    val a = produceState(0) { }
}

@Composable
fun Noinspection() {
    //noinspection ProduceStateDoesNotAssignValue
    val a = produceState(0) { }
}

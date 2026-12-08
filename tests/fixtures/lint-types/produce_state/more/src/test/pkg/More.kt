package test.pkg

import android.content.Context
import android.util.Log
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

typealias PS = ProduceStateScope<Int>
interface MyScope : ProduceStateScope<Int>
class Holder2 { var value = 0 }

fun ta(s: PS) {}
fun mine(s: MyScope) {}
fun CoroutineScope.onScope() {}
fun MutableState<Int>.bump() {}
fun State<Int>.read() {}
fun <T : MutableState<Int>> boundedMutable(t: T) {}
fun ctx(c: Context) {}
fun <T> factory(): suspend ProduceStateScope<T>.() -> Unit = {}
suspend fun ProduceStateScope<Int>.ref() {}

object Obj { fun take(s: ProduceStateScope<Int>) {} }
class WithCompanion { companion object { fun take(s: MutableState<Int>?) {} fun plain() {} } }

@Composable
fun More(ctxt: Context, ms: MutableState<Int>, h: Holder2) {
    val a = produceState(0, producer = ProduceStateScope<Int>::ref)
    val b = produceState(0, producer = factory())
    val c = produceState(0) { ta(this) }
    val d = produceState(0) { onScope() }
    val e = produceState(0) { ms.bump() }
    val f = produceState(0) { ms.read() }
    val g = produceState(0) { boundedMutable(ms) }
    val i = produceState(0) { ctx(ctxt) }
    val j = produceState(0) { Log.d("a", "b") }
    val k = produceState(0) { java.util.Objects.hash(this) }
    val l = produceState(0) { with(ms) { value = 1 } }
    val m = produceState(0) { with(h) { value = 1 } }
    val n = produceState(0) { h.apply { value = 2 } }
    val o = produceState(0) { run { value = 1 } }
    val p = produceState(0) { launch(Dispatchers.IO) { value = 1 } }
    val q = produceState(0) { Runnable { }.run() }
    val r = produceState(0) { Obj.take(this) }
    val s = produceState(0) { WithCompanion.take(null) }
    val t = produceState(0) { WithCompanion.plain() }
    val u = produceState(0) { fun loc(s: ProduceStateScope<Int>) {}; loc(this) }
    val v = produceState(0) { fun loc2() {}; loc2() }
    val w = produceState(0) { val x by lazy { 1 } }
    val x = produceState(0) { if (true) h.value = 1 else h.value = 2 }
    val y = produceState(0) { when { true -> value = 1 } }
    val z = produceState(0) { h.value = 1; ms.value = 2 }
}

class Container {
    val prop: Int
        @Composable get() = produceState(0) { }.value

    @Composable
    fun Member() {
        val a = produceState(0) { }
        @Composable fun Local() { produceState(0) { } }
        val nested = produceState(0) { produceState(1) { } }
    }
}

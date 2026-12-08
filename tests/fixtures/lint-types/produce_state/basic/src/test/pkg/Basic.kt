package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.produceState as ps
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch

fun ProduceStateScope<Int>.helper() {}
fun helperParam(scope: ProduceStateScope<Int>) {}
fun helperMutable(s: MutableState<Int>) {}
fun helperNullable(s: MutableState<Int>?) {}
fun helperState(s: State<Int>) {}
fun <T> helperGeneric(t: T) {}
fun <T : ProduceStateScope<Int>> helperBounded(t: T) {}
fun plain(x: Int) {}

@Composable
fun Positives(flow: Flow<Int>) {
    val a = produceState(0) { }
    val b = produceState(0) { delay(1) }
    val c = produceState(0, flow) { flow.collect { plain(it) } }
    val d = produceState(initialValue = 0, producer = { })
    val e = ps(0) { }
    val f = androidx.compose.runtime.produceState(0) { }
    val g = produceState(0) { awaitDispose { } }
    val h = produceState(0) { helperState(this) }
    val i = produceState(0) { helperGeneric(this) }
    val j = produceState(0) { var x = 0; x = 1 }
    val k = produceState(0) { launch { plain(1) } }
    val l = produceState(0, 1, 2) { }
    val m = produceState(0, 1, 2, 3) { }
    val n = produceState(0, 1, 2, 3, 4) { }
    val o = produceState(0) { with(this) { } }
}

@Composable
fun Negatives(flow: Flow<Int>, other: MutableState<Int>) {
    val a = produceState(0) { value = 1 }
    val b = produceState(0) { this.value = 1 }
    val c = produceState(0) { value += 1 }
    val d = produceState(0) { value++ }
    val e = produceState(0) { --value }
    val f = produceState(0) { flow.collect { value = it } }
    val g = produceState(0) { launch { value = 2 } }
    val h = produceState(0) { other.value = 1 }
    val i = produceState(0) { helper() }
    val j = produceState(0) { helperParam(this) }
    val k = produceState(0) { helperMutable(other) }
    val l = produceState(0) { helperNullable(null) }
    val m = produceState(0) { helperBounded(this) }
    val n = produceState(0) { var value = 0; value++ }
    val o = produceState(0) { mutableStateOf(1).value = 2 }
    val p = produceState(0) { val s = mutableStateOf(1); s.value = 3 }
}

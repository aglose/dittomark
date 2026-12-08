package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState

fun anyThing(x: Any) {}
fun anyThing(s: ProduceStateScope<Int>) {}
fun <T> T.unboundedExt() {}
fun <T : ProduceStateScope<Int>> T.boundedExt() {}
fun <T : MutableState<Int>> T.boundedMsExt() {}

object ObjState : MutableState<Int> {
    override var value: Int = 0
    override fun component1(): Int = value
    override fun component2(): (Int) -> Unit = { value = it }
}

object PlainObj {
    var value = 0
}

class Recv2 {
    var value = 0
    fun self(): Recv2 = this
}

@Composable
fun AnonymousFunctions() {
    val a = produceState(0, producer = fun ProduceStateScope<Int>.() { anyThing(this) })
    val b = produceState(0, producer = fun ProduceStateScope<Int>.() { this.value = 1 })
    val c = produceState(0, producer = fun ProduceStateScope<Int>.() { unboundedExt() })
    val d = produceState(0) { val g = fun ProduceStateScope<Int>.() { value = 1 } }
    val e = produceState(0) { val g = fun Recv2.() { value = 1 } }
    val f = produceState(0) { val g = fun Recv2.(): Int { value = 1; return 0 } }
}

@Composable
fun Receivers(r: Recv2) {
    val a = produceState(0) { unboundedExt() }
    val b = produceState(0) { boundedExt() }
    val c = produceState(0) { mutableStateOf(1).boundedMsExt() }
    val d = produceState(0) { ObjState.value = 1 }
    val e = produceState(0) { PlainObj.value = 1 }
    val f = produceState(0) { r.self().value = 1 }
    val g = produceState(0) { r.apply { value = 1 } }
    val h = produceState(0) { r.also { it.value = 1 } }
    val i = produceState(0) { r.let { value = 1 } }
    val j = produceState(0) { with(r) { this@produceState.value = 1 } }
    val k = produceState(0) { val ext: ProduceStateScope<Int>.() -> Unit = {}; ext() }
    val l = produceState(0) { val ext: ProduceStateScope<Int>.() -> Unit = {}; this.ext() }
}

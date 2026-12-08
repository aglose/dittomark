package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.ReusableContent
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.remember as rem
import androidx.compose.runtime.saveable.rememberSaveable

fun doSomething() {}
fun returnsInt(): Int = 1
fun <T> generic(t: T): T = t
fun nullableUnit(): Unit? = null
typealias U = Unit
fun aliased(): U {}
fun Int.ext() {}
val unitProp: Unit = Unit
val unitGetter: Unit get() = Unit

class Holder {
    fun act() {}
    val u: Unit = Unit
}

object Obj {
    fun act() {}
}

@Composable
fun Basic(h: Holder, nh: Holder?) {
    remember(doSomething()) { 1 }
    remember(Unit) { 1 }
    remember((Unit)) { 1 }
    remember(kotlin.Unit) { 1 }
    remember(returnsInt()) { 1 }
    remember(doSomething(), doSomething()) { 1 }
    remember(1, 2, doSomething()) { 1 }
    remember(1, 2, 3, doSomething()) { 1 }
    remember(doSomething(), 1, 2, 3) { 1 }
    remember(key1 = doSomething()) { 1 }
    remember(key1 = 1, key2 = doSomething()) { 1 }
    remember(unitProp) { 1 }
    remember(unitGetter) { 1 }
    remember(h.act()) { 1 }
    remember(h.u) { 1 }
    remember(nh?.act()) { 1 }
    remember(Obj.act()) { 1 }
    remember(generic(Unit)) { 1 }
    remember(generic(doSomething())) { 1 }
    remember(println("x")) { 1 }
    remember(run { doSomething() }) { 1 }
    remember(if (h.u == Unit) doSomething() else doSomething()) { 1 }
    remember(when { else -> doSomething() }) { 1 }
    remember(Unit.also { }) { 1 }
    remember(nullableUnit()) { 1 }
    remember(aliased()) { 1 }
    remember(1.ext()) { 1 }
    remember(doSomething() as Any) { 1 }
    remember(Unit as Any) { 1 }
    remember(listOf(Unit)[0]) { 1 }
    remember(mutableStateOf(Unit).value) { 1 }
    remember(Thread.sleep(1)) { 1 }
    remember(StringBuilder().setLength(0)) { 1 }
    remember({ doSomething() }) { 1 }
    remember(::doSomething) { 1 }
    val local = doSomething()
    remember(local) { 1 }
    fun loc() {}
    remember(loc()) { 1 }
    remember((doSomething())) { 1 }
    rem(doSomething()) { 1 }
    androidx.compose.runtime.remember(doSomething()) { 1 }
    rememberSaveable(doSomething()) { 1 }
    test.other.remember(doSomething()) { 1 }
    test.other.key(doSomething()) {}
}

@Composable
fun Effects() {
    LaunchedEffect(doSomething()) {}
    LaunchedEffect(Unit) {}
    LaunchedEffect(doSomething(), doSomething()) {}
    LaunchedEffect(1, 2, doSomething()) {}
    LaunchedEffect(1, 2, 3, doSomething()) {}
    DisposableEffect(doSomething()) { onDispose {} }
    DisposableEffect(1, doSomething()) { onDispose {} }
    DisposableEffect(1, 2, 3, doSomething()) { onDispose {} }
    val s = produceState(0, doSomething()) { }
    val s2 = produceState(doSomething()) { }
    val s3 = produceState(0, 1, 2, 3, doSomething()) { }
    val s4 = produceState(initialValue = 0, key1 = doSomething()) { }
    ReusableContent(doSomething()) {}
    key(doSomething()) {}
    key(1, doSomething()) {}
    key(*arrayOf(doSomething())) {}
    key(Unit) {}
    val r = remember(doSomething()) { 1 }
    var x = 0
    x = remember(doSomething()) { 1 }
    println(remember(doSomething()) { 1 } + x + s.value + s2.value.hashCode() + s3.value + s4.value + r)
}

@Suppress("OpaqueUnitKey")
@Composable
fun Suppressed() {
    remember(doSomething()) { 1 }
}

@Composable
fun SuppressedLocal() {
    @Suppress("OpaqueUnitKey")
    val a = remember(doSomething()) { 1 }
    println(a)
}

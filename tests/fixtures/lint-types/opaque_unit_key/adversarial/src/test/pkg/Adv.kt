package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.*
import test.other.LaunchedEffect
import java.util.concurrent.CompletableFuture

fun doSomething() {}
typealias UnitAlias = Unit
val delegated: Unit by lazy { }

class Scope {
    fun key(key1: Any?, block: () -> kotlin.Unit) = block()
    fun go() {
        key(doSomething()) {}
    }
}

fun Any.produceState(key1: Any?, block: () -> kotlin.Unit) = block()

@Composable
fun LocalShadow() {
    fun remember(key1: Any?, calculation: () -> Int): Int = calculation()
    remember(doSomething()) { 1 }
}

@Composable
fun ExplicitImportWins() {
    LaunchedEffect(doSomething()) {}
}

@Composable
fun MemberWins(s: Scope) {
    with(s) {
        key(doSomething()) {}
    }
    s.key(doSomething()) {}
    produceState(doSomething()) {}
}

@Composable
fun <T : kotlin.Unit> Bounded(t: T, n: kotlin.Unit?) {
    remember(t) { 1 }
    remember(n) { 1 }
}

@Composable
fun <T> Generic(t: T) {
    remember(t) { 1 }
}

@Composable
fun Names() {
    remember(UnitAlias) { 1 }
    remember(test.other.Unit2) { 1 }
    remember(delegated) { 1 }
}

@Composable
fun LocalUnitName() {
    val Unit = doSomething()
    remember(Unit) { 1 }
}

@Composable
fun Receivers() {
    with(kotlin.Unit) { remember(this) { 1 } }
    kotlin.Unit.run { remember(this) { 1 } }
}

@Composable
fun Java() {
    remember(CompletableFuture.runAsync { }.get()) { 1 }
    remember(System.gc()) { 1 }
    remember(ArrayList<Int>().clear()) { 1 }
}

@Composable
fun Anon() {
    remember((fun() {})()) { 1 }
    remember((::doSomething)()) { 1 }
    remember({ doSomething() }()) { 1 }
}

@Composable
fun Delegates() {
    val v by remember(doSomething()) { mutableStateOf(1) }
    println(v)
}

@Composable
fun Location() {
    remember(
        doSomething()
    ) { 1 }
    remember(doSomething() /* c */, 1) { 1 }
    remember(
        if (true) {
            doSomething()
        } else {
            doSomething()
        }
    ) { 1 }
}

@SuppressLint("OpaqueUnitKey")
@Composable
fun SuppressedLint() {
    remember(doSomething()) { 1 }
}

@Composable
fun Mixed() {
    remember(kotlin.Unit.apply { }) { 1 }
    remember<kotlin.Unit>(doSomething()) { kotlin.Unit }
    remember(doSomething(), calculation = { 1 })
    remember(key2 = doSomething(), key1 = 1) { 1 }
    remember(key1 = run { doSomething() }) { 1 }
    remember(throw Exception()) { 1 }
    remember(null) { 1 }
    remember(unresolved()) { 1 }
    remember(doSomething(), unresolved()) { 1 }
    LaunchedEffect(key1 = doSomething()) {}
    androidx.compose.runtime.LaunchedEffect(doSomething()) {}
    DisposableEffect(doSomething(), doSomething(), doSomething()) { onDispose {} }
    DisposableEffect(keys = *arrayOf(doSomething())) { onDispose {} }
    DisposableEffect(*arrayOf(Unit), doSomething()) { onDispose {} }
    ReusableContent(doSomething()) {}
    key(test.other.doOther()) {}
}

@Composable
fun Inline() {
    listOf(1).forEach { remember(doSomething()) { it } }
    val f = @Composable { remember(doSomething()) { 1 } }
    f()
    val g = fun() { doSomething() }
    remember(g()) { 1 }
}

class Getters {
    val p: Int
        @Composable get() {
            return remember(doSomething()) { 1 }
        }
}

package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.key as k
import androidx.compose.runtime.remember
import androidx.compose.runtime.LaunchedEffect

fun doSomething() {}
fun <T> id(t: T): T = t
fun Unit.again(): Unit = this

class Model {
    var anything: Any = Unit
    val unitAny: Any = Unit
}

@Composable
fun Casts(a: Any, m: Model, c: Boolean, u: Unit) {
    if (a is Unit) {
        remember(a) { 1 }
    }
    if (m.anything is Unit) {
        remember(m.anything) { 1 }
    }
    remember(a as Unit) { 1 }
    remember(a as? Unit) { 1 }
    remember(if (c) doSomething() else null) { 1 }
    remember(id<Any>(Unit)) { 1 }
    remember(Unit.let { it }) { 1 }
    remember(listOf(Unit).first()) { 1 }
    remember(Unit.again()) { 1 }
    remember(m.unitAny) { 1 }
    remember(u) { 1 }
    remember(u.again()) { 1 }
    remember<Int>(doSomething()) { 1 }
    k(doSomething()) {}
    androidx.compose.runtime.key(doSomething()) {}
    //noinspection OpaqueUnitKey
    remember(doSomething()) { 1 }
    LaunchedEffect(doSomething()) { doSomething() }
    LaunchedEffect(true) { remember(doSomething()) { 1 } }
    val f: () -> Unit = { remember(doSomething()) { 1 } }
    f()
    val g = { x: Unit -> remember(x) { 1 } }
    g(Unit)
    listOf(Unit).forEach { remember(it) { 1 } }
}

class Holder {
    val prop: Int
        @Composable get() = remember(doSomething()) { 1 }
}

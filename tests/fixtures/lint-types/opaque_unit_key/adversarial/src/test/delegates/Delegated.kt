package test.delegates

import androidx.compose.runtime.*
import kotlin.properties.Delegates
import kotlin.reflect.KProperty

fun doSomething() {}
val topTyped: Unit by lazy { }
val topInferred by lazy { doSomething() }
var topObs: Unit by Delegates.observable(Unit) { _, _, _ -> }

class UnitDelegate {
    operator fun getValue(thisRef: Any?, property: KProperty<*>): Unit = Unit
}
val topCustom: Unit by UnitDelegate()
val topCustomInferred by UnitDelegate()

class Mem {
    val memTyped: Unit by lazy { }
    val memPlain: Unit = Unit
}

@Composable
fun Use(m: Mem) {
    remember(topTyped) { 1 }
    remember(topInferred) { 1 }
    remember(topObs) { 1 }
    remember(topCustom) { 1 }
    remember(topCustomInferred) { 1 }
    remember(m.memTyped) { 1 }
    remember(m.memPlain) { 1 }
    val locTyped: Unit by lazy { }
    remember(locTyped) { 1 }
    val locInferred by lazy { doSomething() }
    remember(locInferred) { 1 }
    val locCustom by UnitDelegate()
    remember(locCustom) { 1 }
    val st = remember { mutableStateOf(Unit) }
    val stv by st
    remember(stv) { 1 }
}

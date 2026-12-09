package test.shadow

import androidx.compose.runtime.*

fun <T> produceState(initialValue: T, producer: suspend () -> Unit): T = initialValue

@Composable
fun StarShadowed() {
    // The same-package function wins over the star import.
    val a = produceState(0) { }
}

@Composable
fun LocalShadowed() {
    fun produceState(x: Int, producer: () -> Unit) {}
    val a = androidx.compose.runtime.produceState(0) { }
    produceState(0) { }
}

class WithMember {
    fun <T> produceState(initialValue: T, producer: () -> Unit) {}
    @Composable
    fun M() {
        produceState(0) { }
    }
}

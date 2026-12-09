package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.produceState

context(ProduceStateScope<Int>)
fun ctxReceiver() {}

context(MutableState<Int>)
fun ctxMutable() {}

@Composable
fun ContextReceivers(ms: MutableState<Int>) {
    val a = produceState(0) { ctxReceiver() }
    val b = produceState(0) { with(ms) { ctxMutable() } }
}

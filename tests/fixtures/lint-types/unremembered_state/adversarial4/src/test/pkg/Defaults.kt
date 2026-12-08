package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf

fun FunDefault(c: @Composable () -> Unit = { mutableStateOf(0) }) {}

fun PlainDefault(c: () -> Unit = { mutableStateOf(1) }) {}

fun AnnotatedDefault(c: () -> Unit = @Composable { mutableStateOf(2) }) {}

fun AnonDefault(c: @Composable () -> Unit = fun() { mutableStateOf(3) }) {}

fun NullableDefault(c: (@Composable () -> Unit)? = { mutableStateOf(4) }) {}

fun LabeledDefault(c: @Composable () -> Unit = lbl@{ mutableStateOf(5) }) {}

fun ParenDefault(c: @Composable () -> Unit = ({ mutableStateOf(6) })) {}

class CtorParam(c: @Composable () -> Unit = { mutableStateOf(7) })

class CtorVal(val c: @Composable () -> Unit = { mutableStateOf(8) })

class Secondary {
    constructor(c: @Composable () -> Unit = { mutableStateOf(9) })
}

@Composable
fun ComposableDefaults(
    s: State<Int> = mutableStateOf(10),
    c: () -> State<Int> = { mutableStateOf(11) },
    d: @Composable () -> Unit = { run { mutableStateOf(12) } },
) {}

typealias Slot = @Composable () -> Unit

fun AliasDefault(c: Slot = { mutableStateOf(13) }) {}

fun ReceiverDefault(c: @Composable Int.() -> Unit = { mutableStateOf(this) }) {}

@Composable
fun Backticks() {
    val a = `mutableStateOf`(14)
    val b = androidx.compose.runtime.`mutableStateOf`(15)
    val c = `CtorVal`()
}

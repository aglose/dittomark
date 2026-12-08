package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

val flow: StateFlow<Int> = MutableStateFlow(0)

fun FunDefault(c: @Composable () -> Unit = { flow.value }) {}

fun PlainDefault(c: () -> Unit = { flow.value }) {}

fun AnnotatedDefault(c: () -> Unit = @Composable { flow.value }) {}

class CtorParam(c: @Composable () -> Unit = { flow.value })

@Composable
fun ComposableDefaults(
    v: Int = flow.value,
    c: () -> Int = { flow.value },
) {}

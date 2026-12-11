// reports a flow chain without a terminal suspend call
package c004

import androidx.compose.runtime.*

interface Flow<T>

fun <T> snapshotFlow(block: () -> T): Flow<T> = TODO()
fun <T, R> Flow<T>.map(transform: (T) -> R): Flow<R> = TODO()
fun update(value: Any?) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        val flow = snapshotFlow { "state" }.map { it.length }
        update(flow)
    }
}

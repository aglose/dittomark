// allows a chained terminal suspend call
package c003

import androidx.compose.runtime.*

interface Flow<T> {
    suspend fun collect(action: (T) -> Unit)
}

fun <T> snapshotFlow(block: () -> T): Flow<T> = TODO()
fun <T, R> Flow<T>.map(transform: (T) -> R): Flow<R> = TODO()

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        snapshotFlow { "state" }
            .map { it.length }
            .collect { println(it) }
    }
}

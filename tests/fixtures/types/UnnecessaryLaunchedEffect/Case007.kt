// reports deferred suspend lambdas
package c007

import androidx.compose.runtime.*

fun register(callback: suspend () -> Unit) = Unit
suspend fun fetch() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register { fetch() }
    }
}

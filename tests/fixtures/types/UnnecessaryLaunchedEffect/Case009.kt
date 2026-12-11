// reports deferred suspend lambdas inside invoked local lambda values
package c009

import androidx.compose.runtime.*

fun register(callback: suspend () -> Unit) = Unit
suspend fun fetch() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        val callback = {
            register { fetch() }
        }
        callback()
    }
}

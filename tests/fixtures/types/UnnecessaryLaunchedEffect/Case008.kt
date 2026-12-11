// reports deferred suspend CoroutineScope receiver lambdas with context receiver calls
package c008

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun register(callback: suspend CoroutineScope.() -> Unit) = Unit

context(CoroutineScope)
suspend fun fetch() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register { fetch() }
    }
}

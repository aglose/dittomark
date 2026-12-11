// allows deferred lambdas that call LaunchedEffect CoroutineScope extensions
package c011

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.launch(block: suspend () -> Unit) = Unit
fun register(callback: () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register {
            launch { update() }
        }
    }
}

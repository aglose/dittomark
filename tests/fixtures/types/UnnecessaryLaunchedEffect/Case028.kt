// reports this references in nested custom CoroutineScope receiver lambdas
package c028

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun register(block: CoroutineScope.() -> Unit) = Unit
fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register {
            consume(this)
        }
    }
}

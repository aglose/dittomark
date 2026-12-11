// reports shadowed implicit LaunchedEffect labels in nested custom CoroutineScope receiver lambdas
package c032

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun register(block: CoroutineScope.() -> Unit) = Unit
fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register LaunchedEffect@ {
            consume(this@LaunchedEffect)
        }
    }
}

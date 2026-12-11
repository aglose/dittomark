// allows local functions that call LaunchedEffect CoroutineScope extensions
package c044

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.launch(block: suspend () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        fun helper() {
            launch { update() }
        }
        helper()
    }
}

// allows LaunchedEffect CoroutineScope calls inside nested non-scope receivers
package c035

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.launch(block: suspend () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        with("value") {
            launch { update() }
        }
    }
}

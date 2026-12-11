// allows calls on LaunchedEffect CoroutineScope
package c013

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.launch(block: suspend () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        launch { update() }
    }
}

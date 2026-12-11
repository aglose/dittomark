// reports calls on nested external CoroutineScope implicit receivers
package c025

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.update() = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        with(scope) {
            update()
        }
    }
}

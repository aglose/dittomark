// reports calls on run external CoroutineScope implicit receivers
package c027

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.update() = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        scope.run {
            update()
        }
    }
}

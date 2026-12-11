// reports external CoroutineScope references
package c015

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        consume(scope)
    }
}

// reports this references in nested external CoroutineScope implicit receivers
package c026

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        with(scope) {
            consume(this)
        }
    }
}

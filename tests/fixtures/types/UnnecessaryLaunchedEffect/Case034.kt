// reports this references in local CoroutineScope receiver functions
package c034

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        fun CoroutineScope.helper() {
            consume(this)
        }
        scope.helper()
    }
}

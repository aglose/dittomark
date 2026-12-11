// reports property reads on external CoroutineScope receivers
package c023

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

val CoroutineScope.ready: Boolean get() = true
fun consume(value: Boolean) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        consume(scope.ready)
    }
}

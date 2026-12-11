// allows implicit effect scope calls inside user run and apply lambdas without receivers
package c037

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.run(block: () -> Unit) = block()
fun CoroutineScope.apply(block: () -> Unit) = block()
fun CoroutineScope.launch(block: suspend () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        scope.run {
            launch { update() }
        }
    }
    LaunchedEffect(Unit) {
        scope.apply {
            launch { update() }
        }
    }
}

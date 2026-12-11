// allows implicit effect scope calls inside user with lambdas without receivers
package c036

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

inline fun with(scope: CoroutineScope, block: () -> Unit) = block()
fun CoroutineScope.launch(block: suspend () -> Unit) = Unit
fun update() = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        with(scope) {
            launch { update() }
        }
    }
}

// allows deferred lambdas that capture the LaunchedEffect CoroutineScope
package c010

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun register(callback: () -> Unit) = Unit
fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register { consume(this) }
    }
}

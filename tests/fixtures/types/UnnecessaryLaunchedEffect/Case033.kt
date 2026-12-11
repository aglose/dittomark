// reports shadowed implicit LaunchedEffect call site labels in nested custom CoroutineScope receiver lambdas
package c033

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

object Other {
    fun LaunchedEffect(block: CoroutineScope.() -> Unit) = Unit
}

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        Other.LaunchedEffect {
            consume(this@LaunchedEffect)
        }
    }
}

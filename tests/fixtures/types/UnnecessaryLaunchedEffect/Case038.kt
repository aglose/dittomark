// allows LaunchedEffect coroutineContext references
package c038

import androidx.compose.runtime.*
import kotlin.coroutines.CoroutineContext

fun consume(context: CoroutineContext) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        consume(coroutineContext)
    }
}

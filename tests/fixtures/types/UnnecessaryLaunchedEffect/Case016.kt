// reports labeled outer CoroutineScope receiver references
package c016

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun CoroutineScope.Example() {
    LaunchedEffect(Unit) {
        consume(this@Example)
    }
}

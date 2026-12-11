// allows direct LaunchedEffect CoroutineScope receiver references
package c014

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        consume(this)
    }
}

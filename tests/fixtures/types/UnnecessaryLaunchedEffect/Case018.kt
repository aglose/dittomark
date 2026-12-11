// allows implicit LaunchedEffect label CoroutineScope receiver references
package c018

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        consume(this@LaunchedEffect)
    }
}

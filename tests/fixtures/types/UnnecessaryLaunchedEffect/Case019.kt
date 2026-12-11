// allows aliased LaunchedEffect label CoroutineScope receiver references
package c019

import androidx.compose.runtime.*
import androidx.compose.runtime.LaunchedEffect as LE
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LE(Unit) {
        consume(this@LE)
    }
}

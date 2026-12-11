// allows property reads with a LaunchedEffect CoroutineScope context receiver
package c042

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

context(CoroutineScope)
val needsScope: Boolean get() = true

fun consume(value: Boolean) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        consume(needsScope)
    }
}

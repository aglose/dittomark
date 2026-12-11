// allows LaunchedEffect CoroutineScope extension property references
package c040

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(active: Boolean) = Unit
val CoroutineScope.isActive: Boolean get() = true

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        consume(isActive)
    }
}

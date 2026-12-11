// allows calls with a LaunchedEffect CoroutineScope context receiver
package c041

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

context(CoroutineScope)
fun update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        update()
    }
}

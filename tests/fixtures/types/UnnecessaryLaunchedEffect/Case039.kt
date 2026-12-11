// allows top-level suspend coroutineContext references
package c039

import androidx.compose.runtime.*
import kotlin.coroutines.coroutineContext as currentCoroutineContext

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        currentCoroutineContext
    }
}

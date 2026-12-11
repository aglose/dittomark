// allows callable references bound to LaunchedEffect CoroutineScope extensions
package c052

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun CoroutineScope.update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        val callback: () -> Unit = ::update
        callback()
    }
}

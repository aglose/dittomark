// reports explicit CoroutineScope receivers in loop syntax
package c047

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

operator fun CoroutineScope.iterator(): Iterator<String> = listOf("value").iterator()
fun consume(value: String) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        for (item in scope) {
            consume(item)
        }
    }
}

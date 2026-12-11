// reports explicit CoroutineScope receivers in destructuring syntax
package c049

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

operator fun CoroutineScope.component1(): String = "value"
fun consume(value: String) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        val (item) = scope
        consume(item)
    }
}

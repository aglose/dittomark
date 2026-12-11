// reports explicit CoroutineScope receivers in loop iterator protocol syntax
package c048

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

class Items

operator fun Items.iterator(): CoroutineScope = TODO()
operator fun CoroutineScope.hasNext(): Boolean = false
operator fun CoroutineScope.next(): String = "value"
fun consume(value: String) = Unit

@Composable
fun Example(items: Items) {
    LaunchedEffect(Unit) {
        for (item in items) {
            consume(item)
        }
    }
}

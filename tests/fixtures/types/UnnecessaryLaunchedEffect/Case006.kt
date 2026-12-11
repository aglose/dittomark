// reports referential equality
package c006

import androidx.compose.runtime.*

@Composable
fun Example(first: Any, second: Any) {
    LaunchedEffect(Unit) {
        first === second
    }
}

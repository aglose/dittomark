// allows local functions that capture the LaunchedEffect CoroutineScope
package c043

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        fun helper() {
            consume(this)
        }
    }
}

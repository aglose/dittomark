// allows labeled LaunchedEffect CoroutineScope receiver references
package c017

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun consume(scope: CoroutineScope) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit, block = effect@ {
        consume(this@effect)
    })
}

// reports calls in nested custom CoroutineScope subtype receiver lambdas
package c029

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

interface MyScope : CoroutineScope

fun register(block: MyScope.() -> Unit) = Unit
fun CoroutineScope.update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register {
            update()
        }
    }
}

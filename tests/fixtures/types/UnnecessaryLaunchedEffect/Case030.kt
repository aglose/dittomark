// allows effect scope receiver calls inside nullable CoroutineScope receiver lambdas
package c030

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun register(block: (CoroutineScope?).() -> Unit) = Unit
fun CoroutineScope.update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        register {
            update()
        }
    }
}

// does not report a different function named LaunchedEffect
package c055

import androidx.compose.runtime.*

object Other {
    fun LaunchedEffect(key: Any?, block: suspend () -> Unit) = Unit
}

fun update() = Unit

@Composable
fun Example() {
    Other.LaunchedEffect(Unit) {
        update()
    }
}

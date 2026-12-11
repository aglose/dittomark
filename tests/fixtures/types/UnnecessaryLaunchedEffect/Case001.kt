// reports LaunchedEffect that only calls non-suspending functions
package c001

import androidx.compose.runtime.*

fun update(value: String) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        update("done")
    }
}

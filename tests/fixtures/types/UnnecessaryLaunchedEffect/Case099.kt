// ignores suspend calls inside unused local functions
package c099

import androidx.compose.runtime.*

fun update() = Unit
suspend fun fetch() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        suspend fun unused() {
            fetch()
        }
        update()
    }
}

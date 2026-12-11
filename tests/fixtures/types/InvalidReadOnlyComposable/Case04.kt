package c4

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

object Content {
    val emitsContent: Unit
        @Composable
        get() {
        }
}

@ReadOnlyComposable
@Composable
fun Example() {
    Content.emitsContent
}

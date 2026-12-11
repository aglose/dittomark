package c3

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

val emitsContent: Unit
    @Composable
    get() {
    }

@ReadOnlyComposable
@Composable
fun Example() {
    emitsContent
}

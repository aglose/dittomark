package c13

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example() {
    repeat(1) {
        EmitsContent()
    }
}

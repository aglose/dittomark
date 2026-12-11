package c6

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun Example(content: @Composable () -> Unit) {
    content()
}

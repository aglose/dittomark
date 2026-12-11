package c17

import androidx.compose.runtime.Composable

@Composable
fun Wrapper(content: @Composable () -> Unit) {
    println(content)
}

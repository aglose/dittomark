package c18

import androidx.compose.runtime.Composable

typealias Slot = @Composable () -> Unit

@Composable
fun Wrapper(content: Slot) {
    println(content)
}

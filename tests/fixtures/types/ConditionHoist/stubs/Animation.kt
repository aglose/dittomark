package androidx.compose.animation

import androidx.compose.runtime.Composable

@Composable
fun AnimatedVisibility(
    visible: Boolean,
    content: @Composable () -> Unit,
) {
}

@Composable
fun <T> Items(
    items: List<T>,
    itemContent: @Composable (T) -> Unit,
) {
}

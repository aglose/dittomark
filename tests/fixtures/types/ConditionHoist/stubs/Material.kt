package androidx.compose.material3

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Text(text: String, modifier: Modifier = Modifier) {
}

@Composable
fun Icon() {
}

@Composable
fun ListItem(
    headlineContent: @Composable () -> Unit,
    trailingContent: @Composable () -> Unit,
) {
}

@Composable
fun Scaffold(
    content: @Composable (PaddingValues) -> Unit,
) {
}

@Composable
fun Surface(
    content: @Composable () -> Unit,
) {
}

@Composable
fun Button(
    onClick: () -> Unit,
    content: @Composable RowScope.() -> Unit,
) {
}

@Composable
fun Card(
    onClick: () -> Unit = {},
    content: @Composable () -> Unit,
) {
}

fun Divider(content: @Composable () -> Unit) {
}

package c20

import androidx.compose.runtime.Composable

@Composable
fun EmitsContent() {
}

val value: Unit
    @Composable
    get() = EmitsContent()

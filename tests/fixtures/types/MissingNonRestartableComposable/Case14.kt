package case14

import androidx.compose.runtime.Composable

@Composable
fun Content() {}

val Wrapper: Unit
    @Composable
    get() = Content()

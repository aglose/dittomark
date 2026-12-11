package case06

import androidx.compose.runtime.Composable

@Composable
fun Content(value: String) {}

@Composable
fun Wrapper(value: String) = Content(value.uppercase())

package case08

import androidx.compose.runtime.Composable

fun defaultValue(): String = "value"

@Composable
fun Content(value: String) {}

@Composable
fun Wrapper(value: String = defaultValue()) = Content(value)

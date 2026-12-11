package case04

import androidx.compose.runtime.Composable

@Composable
fun ValueContent(): String = "value"

@Composable
fun Wrapper() = ValueContent()

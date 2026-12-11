package case02

import androidx.compose.runtime.Composable
import androidx.compose.ui.tooling.preview.Preview

@Preview
annotation class Variants

@Composable
fun Content() {}

@Preview
@Composable
fun DirectPreview() = Content()

@Variants
@Composable
fun CustomPreview() = Content()

package case03

import androidx.compose.runtime.Composable

// A local annotation named Preview is not compose's: the function is no preview.
annotation class Preview

@Composable
fun Content() {}

@Preview
@Composable
fun PreviewContent() = Content()

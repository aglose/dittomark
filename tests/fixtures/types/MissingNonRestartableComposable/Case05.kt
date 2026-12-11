package case05

import androidx.compose.runtime.Composable

@Composable
fun Content(value: String) {}

@Composable
fun BlockWrapper(value: String) {
    Content(value)
}

@Composable
fun ParenthesizedWrapper(value: String) = (((Content(value))))

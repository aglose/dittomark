package case09

import androidx.compose.runtime.Composable

object Defaults

@Composable
fun Content(value: String, defaults: Defaults) {}

@Composable
fun Wrapper(value: String = "value", defaults: Defaults = Defaults) =
    Content(value, defaults)

package case07

import androidx.compose.runtime.Composable

object Defaults

enum class Choice { First }

@Composable
fun Content(text: String, count: Int, defaults: Defaults, choice: Choice, host: Host) {}

class Host {
    @Composable
    fun Wrapper() = Content("fixed", 1 + 2, Defaults, Choice.First, this)
}

// reports a wrapper that passes compiler-static values

object Defaults

enum class Choice { First }

@Composable
fun Content(text: String, count: Int, defaults: Defaults, choice: Choice, host: Host) {}

class Host {
    @Composable
    fun Wrapper() = Content("fixed", 1 + 2, Defaults, Choice.First, this)
}

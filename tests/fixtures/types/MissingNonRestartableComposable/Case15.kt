package case15

import androidx.compose.runtime.Composable

class Content {
    @Composable
    fun Render() {}
}

@Composable
fun Child(callback: () -> Unit, vararg values: String) {}

@Composable
fun FunctionParameterWrapper(content: @Composable () -> Unit) = content()

@Composable
fun LambdaArgumentWrapper() = Child({}, "value")

@Composable
fun SpreadWrapper(values: Array<String>) = Child({}, *values)

@Composable
fun SafeCallWrapper(content: Content?) {
    content?.Render()
}

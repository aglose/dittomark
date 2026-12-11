package c20

import androidx.compose.runtime.Composable

interface Screen {
    @Composable
    fun Content()
}

abstract class Base {
    @Composable
    open fun Render() = Unit

    @Composable
    abstract fun AbstractRender()
}

class Child : Base() {
    @Composable
    override fun Render() = Unit
}

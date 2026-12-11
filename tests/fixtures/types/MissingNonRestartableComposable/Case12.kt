package case12

import androidx.compose.runtime.Composable

@Composable
fun Content() {}

@Composable
inline fun InlineWrapper() = Content()

open class Base {
    @Composable
    open fun OpenWrapper() = Content()
}

class Implementation : Base() {
    @Composable
    override fun OpenWrapper() = Content()
}

interface Contract {
    @Composable
    fun InterfaceWrapper() = Content()
}

fun Host() {
    @Composable
    fun LocalWrapper() = Content()
}

@Composable
inline fun InlineChild() = Content()

@Composable
fun InlineChildWrapper() = InlineChild()

@Composable
fun OpenChildWrapper(base: Base) = base.OpenWrapper()

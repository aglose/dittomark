package c31

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

class Token(val id: Int) {
    override fun equals(other: Any?): Boolean = other is Token && other.id == id

    override fun hashCode(): Int = id
}

@Composable
fun Example(token: Token?, other: Token): String =
    if (token != null && token !== other) stringResource(1) else stringResource(2)

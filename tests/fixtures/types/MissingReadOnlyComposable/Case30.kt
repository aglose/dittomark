package c30

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

data class Token(val id: Int)

@Composable
fun Example(token: Token, other: Token): String =
    if (token == other) stringResource(1) else stringResource(2)

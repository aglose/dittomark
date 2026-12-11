package c29

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

@Composable
fun Example(count: Int, other: String?): String =
    if (count > 0 && other != null) stringResource(1) + count else stringResource(2)

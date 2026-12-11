package c37

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

@Composable
fun Example(): Pair<String, Lazy<Int>> = stringResource(1) to lazy { 1 }

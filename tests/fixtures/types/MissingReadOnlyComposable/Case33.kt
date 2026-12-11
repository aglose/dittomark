package c33

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.util.fastMap

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

@Composable
fun Example(ids: List<Int>): String = ids.fastMap { stringResource(it) }.joinToString()

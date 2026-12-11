package c26

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

@Composable
fun Example(value: String?): String = value?.let { stringResource(1) }.orEmpty()

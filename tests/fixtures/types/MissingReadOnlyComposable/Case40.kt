package c40

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

class Label(val text: String)

@Composable
operator fun Label.plus(other: String): Label = Label(text + other)

@Composable
fun Example(label: Label): Label = label + stringResource(1)

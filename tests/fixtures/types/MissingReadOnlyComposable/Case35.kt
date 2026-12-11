package c35

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

@Composable
fun Text(text: String) {
}

@Composable
fun Example() {
    Text(stringResource(1))
}

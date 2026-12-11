package branchruntime

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Modifier

@Composable fun LoadedContent(modifier: Modifier = Modifier) {}
@Composable fun LoadedContent(label: String, modifier: Modifier = Modifier) {}
@Composable fun LoadingContent(modifier: Modifier = Modifier) {}
fun Modifier.padding(): Modifier = this
fun factory(modifier: Modifier): Modifier = Modifier
@Composable fun EmptyContent() {}
@Composable fun ValueContent(modifier: Modifier = Modifier): Int = 1
@Composable @ReadOnlyComposable fun ReadOnlyContent(modifier: Modifier = Modifier) {}
fun PlainContent(modifier: Modifier = Modifier) {}
@Composable fun Container(modifier: Modifier, content: @Composable () -> Unit) { content() }
object Components {
    @Composable fun Loaded(modifier: Modifier = Modifier) {}
    @Composable fun Loading(modifier: Modifier = Modifier) {}
}

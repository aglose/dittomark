package case27

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

@Composable
fun Content(state: Int, modifier: Modifier, LoadingContent: @Composable () -> Unit) {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
}

package case28

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

@Composable
fun Content(state: Int, modifier: Modifier, slot: @Composable (Modifier) -> Unit) {
    if (state == 0) slot(modifier) else LoadingContent()
}

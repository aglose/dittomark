package case26

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

typealias LayoutModifier = Modifier

@Composable
fun Content(state: Int, modifier: LayoutModifier = Modifier) {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
}

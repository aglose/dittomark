package case22

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

@Composable
fun Content(state: Int, modifier: Modifier = Modifier, otherModifier: Modifier = Modifier, enabled: Boolean = true) {
    if (state == 0) LoadingContent(if (enabled) modifier else Modifier) else LoadedContent(modifier)
}

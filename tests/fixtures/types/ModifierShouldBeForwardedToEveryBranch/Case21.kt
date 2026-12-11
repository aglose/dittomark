package case21

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

@Composable
fun Content(state: Int, modifier: Modifier = Modifier, otherModifier: Modifier = Modifier, enabled: Boolean = true) {
    if (state == 0) LoadingContent(otherModifier) else LoadedContent(modifier)
}

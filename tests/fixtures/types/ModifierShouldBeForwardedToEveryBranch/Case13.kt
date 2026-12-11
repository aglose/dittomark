package case13

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

@Composable
fun Content(state: Int, modifier: Modifier = Modifier, otherModifier: Modifier = Modifier, enabled: Boolean = true) {
    if (state == 0) LoadedContent(modifier.padding()) else LoadingContent(Modifier.then(modifier))
}

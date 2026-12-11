package case20

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

@Composable
fun Content(state: Int, modifier: Modifier = Modifier, otherModifier: Modifier = Modifier, enabled: Boolean = true) {
    when (val modifier = Modifier) { Modifier -> LoadingContent(); else -> LoadedContent(modifier) }
}

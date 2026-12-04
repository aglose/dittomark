// resolves modifier type aliases

import androidx.compose.ui.Modifier
typealias LayoutModifier = Modifier
@Composable
fun Content(state: Int, modifier: LayoutModifier = Modifier) {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
}

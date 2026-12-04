// does not mistake a shadowing slot for a same named declaration

import androidx.compose.ui.Modifier
@Composable
fun Content(state: Int, modifier: Modifier, LoadingContent: @Composable () -> Unit) {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
}

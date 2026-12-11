package case25

import androidx.compose.runtime.Composable
import branchruntime.LoadedContent
import branchruntime.LoadingContent
import androidx.compose.ui.Modifier

@Composable
fun Content(loading: Boolean, modifier: Modifier) {
    if (loading) {
        LoadedContent(modifier)
    } else {
        LoadingContent()
    }
}

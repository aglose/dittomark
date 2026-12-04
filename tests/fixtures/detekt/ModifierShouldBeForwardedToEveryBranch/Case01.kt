// reports the omitted call rather than its forwarding sibling

package sample
import com.example.compose.fake.Composable
import com.example.compose.fake.LoadedContent
import com.example.compose.fake.LoadingContent
import androidx.compose.ui.Modifier

@Composable
fun Content(loading: Boolean, modifier: Modifier) {
    if (loading) {
        LoadedContent(modifier)
    } else {
        LoadingContent()
    }
}

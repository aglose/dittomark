// does not mistake a shadowing slot for a same named declaration

import androidx.compose.ui.Modifier
@Composable
fun Content(state: Int, modifier: Modifier = Modifier, otherModifier: Modifier = Modifier, enabled: Boolean = true) {
    $body
}

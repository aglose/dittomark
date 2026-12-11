package case11

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.animation.AnimatedVisibility

@Composable
fun Content(expanded: Boolean, showHint: Boolean) {
    AnimatedVisibility(visible = expanded) {
        if (showHint) {
            Text("Hint")
        }
    }
}

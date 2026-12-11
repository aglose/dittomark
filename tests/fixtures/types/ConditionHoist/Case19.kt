package case19

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

val BoxScope.isExpanded: Boolean
    get() = maxWidth > 600

@Composable
fun Content() {
    Box {
        if (isExpanded) {
            Text("Visible")
        }
    }
}

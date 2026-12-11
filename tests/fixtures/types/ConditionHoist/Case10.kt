package case10

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(showIcon: Boolean) {
    ListItem(
        headlineContent = {
            Text("Title")
        },
        trailingContent = {
            if (showIcon) {
                Icon()
            }
        },
    )
}

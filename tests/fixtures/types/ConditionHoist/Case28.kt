package case28

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(items: List<String>, show: Boolean) {
    Column {
        if (show) {
            items.forEach { Text(it) }
        }
    }
}

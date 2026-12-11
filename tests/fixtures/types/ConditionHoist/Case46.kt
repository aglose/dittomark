package case46

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(items: List<String>, count: Int) {
    Row {
        if (items.isNotEmpty() && count > 2 || items.size == 3) {
            Text("a")
        }
    }
}

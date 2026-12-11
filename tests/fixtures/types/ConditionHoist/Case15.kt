package case15

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

data class Item(val name: String, val visible: Boolean)

@Composable
fun Content(items: List<Item>) {
    Column {
        items.forEach { item ->
            if (item.visible) {
                Text(item.name)
            }
        }
    }
}

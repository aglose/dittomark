package case14

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(showText: Boolean) {
    Column {
        val label = "Hello"
        if (showText) {
            Text(label)
        }
    }
}

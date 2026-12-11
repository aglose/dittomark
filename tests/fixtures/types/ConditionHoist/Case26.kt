package case26

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

fun Content(showText: Boolean) {
    Column {
        if (showText) {
            Text("Hello")
        }
    }
}

package case55

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@androidx.compose.runtime.Composable
fun Content(show: Boolean) {
    Column {
        if (show) {
            Text("a")
        }
    }
}

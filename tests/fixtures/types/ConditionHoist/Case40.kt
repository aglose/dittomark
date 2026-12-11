package case40

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(show: Boolean) {
    Box {
        Column {
            if (show) {
                Text("a")
            }
        }
    }
}

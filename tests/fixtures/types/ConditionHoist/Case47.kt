package case47

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(show: Boolean) {
    val slot: @Composable () -> Unit = {
        Column {
            if (show) Text("a")
        }
    }
    slot()
}

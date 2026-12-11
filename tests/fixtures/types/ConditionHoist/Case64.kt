package case64

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(show: Boolean) {
    Surface {
        if (show) {
            Row {
                Text("a")
            }
        }
    }
}

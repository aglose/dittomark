package case39

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

fun <T> runLater(block: () -> T): T = block()

@Composable
fun Content(show: Boolean) {
    runLater {
        Surface {
            if (show) {
                Text("a")
            }
        }
    }
}

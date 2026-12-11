package case63

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

enum class Mode { A, B }

@Composable
fun Content(mode: Mode) {
    Column {
        if (mode == Mode.A) {
            Text("a")
        }
    }
}

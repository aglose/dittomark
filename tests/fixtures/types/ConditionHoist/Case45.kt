package case45

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

class Screen(val show: Boolean) {
    @Composable
    fun Content() {
        Column {
            if (show && !show.not()) {
                Text("a")
            }
        }
    }
}

package case59

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

class Holder {
    val show = true
    @Composable
    fun Content() {
        Box {
            if (this@Holder.show) {
                Text("a")
            }
        }
    }
}

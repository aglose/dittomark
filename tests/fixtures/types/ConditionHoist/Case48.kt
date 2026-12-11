package case48

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

interface Slot {
    @Composable
    fun Draw()
}

@Composable
fun Content(show: Boolean) {
    Column {
        if (show) {
            val s = object : Slot {
                @Composable
                override fun Draw() {
                    Text("a")
                }
            }
        }
    }
}

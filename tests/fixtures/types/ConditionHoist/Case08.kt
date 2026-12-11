package case08

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(showText: Boolean) {
    Column {
        if (showText) {
            Text("Hello")
        } else {
            val content: @Composable () -> Unit = {
                Text("Fallback")
            }
        }
    }
}

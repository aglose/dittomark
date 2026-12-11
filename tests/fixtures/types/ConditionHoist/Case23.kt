package case23

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(showText: Boolean) {
    Scaffold {
        if (showText) {
            Text("Hello")
        }
    }
}

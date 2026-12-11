package case24

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(showText: Boolean, modifier: Modifier) {
    Column(modifier = modifier) {
        if (showText) {
            Text("Hello")
        }
    }
}

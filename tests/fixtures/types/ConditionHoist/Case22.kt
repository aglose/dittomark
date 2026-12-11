package case22

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.animation.Items

@Composable
fun Content(showText: Boolean) {
    Items(listOf("Hello")) { item ->
        if (showText) {
            Text(item)
        }
    }
}

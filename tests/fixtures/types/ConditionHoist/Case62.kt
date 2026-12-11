package case62

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(text: String?) {
    Column {
        if (text != null && text.length > 3) {
            Text(text)
        }
    }
}

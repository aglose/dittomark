package case07

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.foundation.text.BasicTextField

@Composable
fun Content(showText: Boolean) {
    BasicTextField { innerTextField ->
        Column {
            if (showText) {
                Text("Hint")
            } else {
                innerTextField()
            }
        }
    }
}

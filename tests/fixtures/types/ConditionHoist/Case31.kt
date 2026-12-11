package case31

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Content(a: Boolean, b: Boolean) {
    Column {
        if (a) {
            Text("a")
        } else if (b) {
            println("b")
        }
    }
}

// allows calls with configured names (upstream runs this with a configured option; here with the defaults)
package c098

import androidx.compose.runtime.*

fun logScreen() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        logScreen()
    }
}

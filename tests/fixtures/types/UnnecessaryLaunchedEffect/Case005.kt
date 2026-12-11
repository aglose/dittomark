// reports assignments with short-circuit expressions
package c005

import androidx.compose.runtime.*

var lastValue = 0

@Composable
fun Example(enabled: Boolean) {
    LaunchedEffect(enabled) {
        lastValue = if (enabled && lastValue > 0) lastValue else 0
    }
}

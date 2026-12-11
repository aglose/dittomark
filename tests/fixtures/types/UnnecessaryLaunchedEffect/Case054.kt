// does not report unresolved calls
package c054

import androidx.compose.runtime.*

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        unresolvedCall()
    }
}

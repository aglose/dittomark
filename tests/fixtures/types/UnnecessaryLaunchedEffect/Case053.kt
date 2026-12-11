// allows callable references bound to LaunchedEffect receiver supertypes
package c053

import androidx.compose.runtime.*

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        val callback: () -> String = ::toString
        callback()
    }
}

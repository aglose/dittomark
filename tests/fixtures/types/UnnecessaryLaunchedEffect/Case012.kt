// reports non-trailing effect lambda arguments
package c012

import androidx.compose.runtime.*

fun update() = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit, { update() })
    LaunchedEffect(key1 = Unit, block = { update() })
    LaunchedEffect(Unit, block = ({ update() }))
}

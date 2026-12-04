package other

import androidx.compose.runtime.Composable

var counter = 0

fun <T> remember(calculation: () -> T): T = calculation()

@Composable
fun NotCompose() {
    remember { counter = 1 }
}

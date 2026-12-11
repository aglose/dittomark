package c12

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

fun trackMetric() {
}

@Composable
fun Example(): Int {
    trackMetric()
    return LocalCount.current
}

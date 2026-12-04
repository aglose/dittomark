package other.mixed

import androidx.compose.runtime.*
import other.Composable
import other.compositionLocalOf

// An explicit import wins over a `*` import.
@Composable
fun mixedLower() {}

@androidx.compose.runtime.Composable
fun mixedQualifiedLower() {}

val mixedBad = compositionLocalOf { 0 }
val mixedStatic = staticCompositionLocalOf { 0 }
val mixedTyped: CompositionLocal<Int> = mixedStatic

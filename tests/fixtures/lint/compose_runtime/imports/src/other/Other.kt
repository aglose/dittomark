package other.user

import other.Composable
import other.CompositionLocal
import other.compositionLocalOf

// Someone else's `Composable` and `CompositionLocal`.
@Composable
fun otherLower() {}

@Composable
fun OtherParams(body: @Composable () -> Unit, text: String) {}

val otherBad = compositionLocalOf { 0 }
val otherTyped: CompositionLocal<Int> = otherBad

package other.alias

import androidx.compose.runtime.Composable
import other.Composable as Other
import other.compositionLocalOf as local

@Composable
fun realLower() {}

@Other
fun otherAliasLower() {}

val otherAliasBad = local { 0 }

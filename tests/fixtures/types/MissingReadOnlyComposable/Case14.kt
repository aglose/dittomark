package c14

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

val LocalCount = compositionLocalOf { 0 }

val token by lazy { 1 }

@Composable
fun Example(): Int = LocalCount.current + token

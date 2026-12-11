package c40

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

val CurrentCount: Int
    @Composable
    get() = LocalCount.current

fun describe(value: String): String = value

@Composable
fun Example(): String = describe(CurrentCount.toString())

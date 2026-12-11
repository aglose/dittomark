package c8

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocal
import androidx.compose.runtime.compositionLocalOf

class Locals {
    operator fun get(index: Int): CompositionLocal<Int> = compositionLocalOf { index }
}

@Composable
fun Example(locals: Locals): Int = locals[0].current

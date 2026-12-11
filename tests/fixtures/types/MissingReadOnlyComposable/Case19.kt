package c19

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

abstract class Base {
    abstract val currentValue: Int
        @Composable get
}

class Child : Base() {
    override val currentValue: Int
        @Composable get() = LocalCount.current
}

package c18

import androidx.compose.runtime.Composable

abstract class Base {
    @Composable
    abstract fun currentValue(): Int
}

class Child : Base() {
    @Composable
    override fun currentValue(): Int = 42
}

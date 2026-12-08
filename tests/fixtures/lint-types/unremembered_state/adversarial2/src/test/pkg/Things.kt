package test.pkg

import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.snapshots.StateFactoryMarker

class Thing : State<Int> {
    override val value = 0
}

class Outer {
    class Nested : State<Int> {
        override val value = 0
    }
}

class Other {
    fun Nested(): Int = 1
}

@StateFactoryMarker
fun mk(i: Int): State<Int> = mutableStateOf(i)

fun mk(s: String?): Int = 1

@StateFactoryMarker
fun mk2(vararg i: Int): State<Int> = mutableStateOf(0)

fun mk2(i: Int): Int = 1

class HasMember {
    fun mutableStateOf(x: Int): Int = x
}

class Foo

fun Foo.mutableStateOf(x: Int): Int = x

fun interface ComposableBlock {
    @androidx.compose.runtime.Composable
    fun invoke()
}

fun TakesBlock(b: ComposableBlock) {}

fun Slot(content: @androidx.compose.runtime.Composable () -> Unit) {}

enum class E : State<Int> {
    A;

    override val value = 0
}

data class DS(override val value: Int) : State<Int>

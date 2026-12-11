package case32

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Over(modifier: Modifier = Modifier, extra: Int = 0) {}

@Composable
fun Over(modifier: Modifier = Modifier, extra: Long = 0L, more: Int = 1) {}

@Composable
fun Hidden(modifier: Modifier = Modifier) {}

@Composable
@Deprecated("hidden", level = DeprecationLevel.HIDDEN)
fun Hidden(modifier: Modifier = Modifier, extra: Int = 0) {}

@Composable
fun Mixed(modifier: Modifier = Modifier, extra: Int = 0) {}

fun Mixed(modifier: Modifier = Modifier, extra: Long = 0L, more: Int = 1) {}

fun Modifier.pad(all: Int): Modifier = this

fun Modifier.pad(horizontal: Int = 0, vertical: Int = 0): Modifier = this

fun Modifier.other(): Modifier = this

fun Other.other(): Modifier = Modifier

class Other

@Composable
fun AgreeingOverloads(state: Int, modifier: Modifier) {
    if (state == 0) Over(modifier) else Over()
}

@Composable
fun HiddenOverload(state: Int, modifier: Modifier) {
    if (state == 0) Hidden(modifier) else Hidden()
}

@Composable
fun DisagreeingOverloads(state: Int, modifier: Modifier) {
    if (state == 0) Over(modifier) else Mixed()
}

@Composable
fun OverloadedChain(state: Int, modifier: Modifier) {
    if (state == 0) Over(modifier.pad(1)) else Over(Modifier.pad(2))
}

@Composable
fun ChainOnModifier(state: Int, modifier: Modifier) {
    if (state == 0) Over(modifier.other()) else Over(Modifier.other())
}

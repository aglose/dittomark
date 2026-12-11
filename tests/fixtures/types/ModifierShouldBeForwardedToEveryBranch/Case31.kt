package case31

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

typealias Mod = Modifier

class Other

@Composable
fun Local(modifier: Modifier = Modifier) {}

@Composable
fun AliasTarget(mod: Mod = Modifier) {}

@Composable
fun Positional(text: String, modifier: Modifier = Modifier, other: Modifier = Modifier) {}

@Composable
fun OtherType(other: Other? = null) {}

@Composable
fun Varargs(vararg texts: String, modifier: Modifier = Modifier) {}

@Composable
fun SameFile(state: Int, modifier: Modifier) {
    if (state == 0) Local(modifier) else Local()
}

@Composable
fun ThroughAlias(state: Int, modifier: Modifier) {
    if (state == 0) AliasTarget(modifier) else AliasTarget()
}

@Composable
fun SecondPosition(state: Int, modifier: Modifier) {
    if (state == 0) Positional("a", modifier) else Positional("b", other = modifier)
}

@Composable
fun NoModifierTarget(state: Int, modifier: Modifier) {
    if (state == 0) Local(modifier) else OtherType()
}

@Composable
fun VarargTarget(state: Int, modifier: Modifier) {
    if (state == 0) Local(modifier) else Varargs("a", "b")
}

@Composable
fun LambdaCall(state: Int, modifier: Modifier, content: @Composable () -> Unit) {
    if (state == 0) Local(modifier) else content()
}

@Composable
fun ModifierSlot(state: Int, modifier: Modifier, slot: @Composable (Modifier) -> Unit) {
    if (state == 0) slot(modifier) else slot(Modifier)
}

@Composable
fun PlainSlot(state: Int, modifier: Modifier, slot: (Modifier) -> Unit) {
    if (state == 0) Local(modifier) else slot(Modifier)
}

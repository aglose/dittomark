package test.pkg

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

@Composable
fun Fine(modifier: Modifier = Modifier) {}

@Composable
fun FineRequired(modifier: Modifier, text: String = "") {}

@Composable
fun BadName(mod: Modifier = Modifier) {}

@Composable
fun BadNameRequired(text: String, other: Modifier) {}

@Composable
fun NullableDefault(modifier: Modifier? = null) {}

@Composable
fun ChainDefault(modifier: Modifier = Modifier.padding(1.dp)) {}

@Composable
fun CompanionDefault(modifier: Modifier = Modifier.Companion) {}

@Composable
fun BadOrder(text: String = "", modifier: Modifier = Modifier) {}

@Composable
fun AllWrong(text: String = "", mod: Modifier = Modifier.padding(2.dp)) {}

@Composable
fun TwoModifiers(first: Modifier, modifier: Modifier = Modifier) {}

@Composable
fun SecondIsChecked(modifier: Modifier = Modifier, inner: Modifier = Modifier) {}

@Composable
fun RowScope.Item(mod: Modifier) {}

@Composable
fun RowScope.ItemOrder(a: Int = 1, modifier: Modifier = Modifier) {}

@Composable
fun Qualified(m: androidx.compose.ui.Modifier = Modifier) {}

@Composable
fun Varargs(vararg mods: Modifier) {}

@Composable
fun FunctionType(factory: () -> Modifier) {}

@Composable
fun ExplicitUnit(mod: Modifier): Unit {}

@Composable
fun ReturnsValue(mod: Modifier): Int = 1

@Composable
fun `Backticked`(`modifier`: Modifier = Modifier) {}

fun NotComposable(mod: Modifier = Modifier) {}

@androidx.compose.runtime.Composable
fun FullyQualifiedAnnotation(mod: Modifier) {}

class Holder {
    @Composable
    fun Member(mod: Modifier) {
        Box(mod)
    }
}

interface Contract {
    @Composable
    fun Abstract(text: String = "", modifier: Modifier = Modifier)
}

@Composable
fun Outer() {
    @Composable
    fun Local(mod: Modifier) {}
    val lambda = @Composable { mod: Modifier -> }
    val anon = @Composable fun(mod: Modifier) {}
}

@Composable
fun DefaultNameRef(modifier: Modifier = DefaultModifier) {}

val DefaultModifier = Modifier

@Composable
fun ParenDefault(modifier: Modifier = (Modifier)) {}

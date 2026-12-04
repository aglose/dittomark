package test.pkg

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.intl.Locale

typealias M = Modifier

class MyModifier : Modifier.Element


@Composable
fun `Backticked`(`mod ifier`: Modifier) {}

@Composable
fun Param(@Suppress("ModifierParameter") mod: Modifier) {}

class Members {
    @Composable
    fun Member(mod: Modifier) {}

    val obj = object {
        @Composable
        fun InLiteral(mod: Modifier) {}
    }

    companion object {
        @Composable
        @JvmStatic
        fun Static(mod: Modifier) {}
    }
}

@Composable
fun Outer() {
    @Composable
    fun Local(mod: Modifier) {}
}

interface Api {
    @Composable
    fun Abstract(mod: Modifier)
}

@Composable
fun DefaultParenthesized(modifier: Modifier = (Modifier)) {}

@Composable
fun DefaultQualified(modifier: Modifier = androidx.compose.ui.Modifier) {}

@Composable
fun DefaultBacktick(modifier: Modifier = `Modifier`) {}

@Composable
fun NonUnit(mod: Modifier): Int = 1


fun NotComposable(mod: Modifier) {}

@Composable
fun Generic(mod: Modifier, t: () -> Unit = {}) {}

@Composable
fun Context.Ext(mod: Modifier = Modifier) {}

@Composable
fun WithLambda(onClick: () -> Unit = {}, modifier: Modifier = Modifier) {}

@Composable
fun FirstOptionalIsVararg(vararg xs: Int, modifier: Modifier = Modifier) {}

// lint takes `modifier: M` (an alias of Modifier: named and typed right, no default) and reports
// nothing; `mod` is never looked at.
@Composable
fun AliasFirstQuiet(modifier: M, mod: Modifier = (Modifier)) {}

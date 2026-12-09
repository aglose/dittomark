package test.pkg

import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.retain.retain

typealias U = Unit

fun consume(u: Unit) = u
fun consumeAny(a: Any) = a
fun <T> consumeGen(t: T) = t

class Host(val context: Context) {
    val prop: Context
        @Composable get() = retain { context }

    val inferred
        @Composable get() = retain { context }

    @Composable
    fun unitGetter() {
        retain { context } // trailing comment
    }

    val delegated by lazy { 1 }
}

@Composable
fun Positions(context: Context, view: View, flag: Boolean) {
    val u: Unit = retain { context }
    val u2: U = retain { context }
    consume(retain { context })
    consumeAny(retain { context })
    consumeGen(retain { context })
    val l: @Composable () -> Unit = {
        retain { context }
        // a comment after the last statement
    }
    val m: @Composable () -> Unit = {
        if (flag) retain { context } else retain { view }
    }
    val n: @Composable () -> Unit = {
        when {
            flag -> retain { context }
            else -> {}
        }
    }
    val o: @Composable () -> Unit = {
        try { retain { context } } catch (e: Exception) {}
    }
    val p: @Composable () -> Unit = {
        for (i in 0..1) retain { context }
    }
    val q: @Composable () -> Unit = {
        retain { context }.toString()
    }
    val r: @Composable () -> Unit = {
        (retain { context })
    }
    val s: @Composable () -> Unit = {
        retain { context } ?: Unit
    }
    val x = retain { context } == context
    retain { context }.let { }
}

@Composable
fun AliasUnit(context: Context): U = retain { context }

@Composable
fun <T> GenericReturn(make: () -> T): T = retain { make() }

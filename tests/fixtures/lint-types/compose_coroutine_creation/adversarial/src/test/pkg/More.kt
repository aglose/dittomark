package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async
import kotlinx.coroutines.launch

typealias Content = @Composable () -> Unit
typealias Plain = () -> Unit

fun takesContent(c: Content) {}
fun takesPlain(c: Plain) {}

@Composable
inline fun InlineRow(content: () -> Unit) { content() }

@Composable
inline fun InlineCol(noinline content: () -> Unit) { content() }

@Composable
fun Shapes(scope: CoroutineScope?, n: Int) {
    takesContent { scope?.launch { } }
    takesPlain { scope?.launch { } }
    InlineRow { scope?.launch { } }
    InlineCol { scope?.launch { } }
    val lz by lazy { scope?.launch { } }
    remember(scope) { scope?.async { } }
    val s = "${scope?.launch { }}"
    when (n) {
        1 -> scope?.launch { }
        else -> try { scope?.async { } } catch (e: Exception) { }
    }
    val sc = scope ?: return
    sc.launch { }.also { it.cancel() }
    @Composable
    fun Inner(j: Any = sc.launch { }) {}
    listOf(sc).map { it.async { } }
    sc.launch { }.let { }
    for (i in 0..1) sc.launch { }
    object { val j = sc.launch { } }
}

class Owner {
    @Composable
    fun Member(scope: CoroutineScope) {
        scope.launch { }
    }

    val prop: Int
        @Composable get() = run { CoroutineScope(kotlin.coroutines.EmptyCoroutineContext).launch { }; 1 }

    companion object {
        @Composable
        fun Companion(scope: CoroutineScope) = scope.async { }
    }
}

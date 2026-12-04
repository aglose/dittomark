package test.pkg

import androidx.compose.ui.input.pointer.PointerInputScope
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

fun take(block: suspend () -> Unit) {}
fun <T> takeValue(block: suspend () -> T) {}

suspend fun PointerInputScope.a(scope: CoroutineScope) {
    listOf(1).forEach { awaitPointerEventScope { } }
    val f: suspend () -> Unit = { awaitPointerEventScope { } }
    val g = suspend { awaitPointerEventScope { } }
    take { awaitPointerEventScope { } }
    takeValue { awaitPointerEventScope { } }
    scope.launch { awaitPointerEventScope { } }
    run { if (true) awaitPointerEventScope { } else null }
    run { awaitPointerEventScope { }; Unit }
    run {
        // comment
        awaitPointerEventScope { }
    }
    run { -> awaitPointerEventScope { } }
    val h = { x: Int -> awaitPointerEventScope { } }
}

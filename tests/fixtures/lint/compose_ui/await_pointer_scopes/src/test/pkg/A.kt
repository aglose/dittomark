package test.pkg

import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.PointerInputEventHandler
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.Modifier

typealias Handler = suspend PointerInputScope.() -> Unit

suspend fun PointerInputScope.a() {
    val (x, y) = awaitPointerEventScope { 1 to 2 }
    val e = this.awaitPointerEventScope { awaitPointerEvent() }
    val f = (awaitPointerEventScope { awaitPointerEvent() }) ?: return
    val g = null ?: awaitPointerEventScope { awaitPointerEvent() }
    val h: Handler = { awaitPointerEventScope { } }
    val i: (suspend PointerInputScope.() -> Unit) = { awaitPointerEventScope { } }
    val j: suspend PointerInputScope.(Int) -> Unit = { awaitPointerEventScope { } }
    val k: suspend PointerInputScope.() -> Unit = fun PointerInputScope.() { }
}

suspend fun PointerInputScope.b(): PointerEvent = this.awaitPointerEventScope { awaitPointerEvent() }

val handler = PointerInputEventHandler { awaitPointerEventScope { } }

fun Modifier.c() = pointerInput(Unit) {
    suspend fun PointerInputScope.local() = awaitPointerEventScope { }
}

fun withDefault(block: suspend PointerInputScope.() -> Unit = { awaitPointerEventScope { } }) {}
fun withDefault2(block: suspend () -> Unit = { }) {}

class Holder {
    val member: suspend PointerInputScope.() -> Unit = { awaitPointerEventScope { } }
    val member2: suspend PointerInputScope.() -> Unit
        get() = { awaitPointerEventScope { } }
}

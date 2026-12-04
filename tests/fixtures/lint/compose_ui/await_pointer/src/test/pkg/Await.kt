package test.pkg

import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import kotlinx.coroutines.coroutineScope

suspend fun PointerInputScope.locals() {
    val event = awaitPointerEventScope { awaitPointerEvent() }
    val event2 = (awaitPointerEventScope { awaitPointerEvent() })
    var event3: PointerEvent = awaitPointerEventScope { awaitPointerEvent() }
    awaitPointerEventScope { awaitPointerEvent() }
    println(awaitPointerEventScope { awaitPointerEvent() })
    val list = listOf(awaitPointerEventScope { awaitPointerEvent() })
    event3 = awaitPointerEventScope { awaitPointerEvent() }
    val elvis = awaitPointerEventScope { awaitPointerEvent() } ?: return
}

suspend fun PointerInputScope.explicitReturn(): PointerEvent {
    return awaitPointerEventScope { awaitPointerEvent() }
}

suspend fun PointerInputScope.explicitReturnParens(): PointerEvent {
    return (awaitPointerEventScope { awaitPointerEvent() })
}

suspend fun PointerInputScope.exprBody() = awaitPointerEventScope { awaitPointerEvent() }

suspend fun PointerInputScope.exprBodyTyped(): PointerEvent = awaitPointerEventScope { awaitPointerEvent() }

suspend fun PointerInputScope.exprBodyUnit(): Unit = awaitPointerEventScope { awaitPointerEvent() }

suspend fun PointerInputScope.exprBodyUnitInferred() = awaitPointerEventScope { }

fun Modifier.inPointerInput() = pointerInput(Unit) {
    val e = awaitPointerEventScope { awaitPointerEvent() }
}

fun Modifier.returnInPointerInput() = pointerInput(Unit) {
    return@pointerInput awaitPointerEventScope { }
}

suspend fun PointerInputScope.inCoroutineScope(): PointerEvent = coroutineScope {
    return@coroutineScope awaitPointerEventScope { awaitPointerEvent() }
}

suspend fun PointerInputScope.lambdaLast(): PointerEvent = run {
    awaitPointerEventScope { awaitPointerEvent() }
}

suspend fun PointerInputScope.lambdaLastUnit() {
    run {
        awaitPointerEventScope { }
    }
}

suspend fun PointerInputScope.labeledReturn(): PointerEvent = run {
    return@run awaitPointerEventScope { awaitPointerEvent() }
}

val handler: suspend PointerInputScope.() -> Unit = {
    awaitPointerEventScope { awaitPointerEvent() }
}

val handlerReturn: suspend PointerInputScope.() -> Unit = {
    return@handlerReturn awaitPointerEventScope { }
}

val handlerValue: suspend PointerInputScope.() -> PointerEvent = {
    awaitPointerEventScope { awaitPointerEvent() }
}

val anon = suspend fun PointerInputScope.(): PointerEvent {
    return awaitPointerEventScope { awaitPointerEvent() }
}

suspend fun PointerInputScope.nested() {
    val outer = run {
        awaitPointerEventScope { awaitPointerEvent() }
    }
}

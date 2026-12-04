package test.other

import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.Modifier

class Fake {
    suspend fun awaitPointerEventScope(block: () -> Int): Int = block()
    suspend fun use() {
        val x = awaitPointerEventScope { 1 }
    }
}

suspend fun PointerInputScope.ok() {
    val a = awaitPointerEventScope { 1 }
    val b = @Suppress("x") awaitPointerEventScope { 1 }
    val c = (awaitPointerEventScope { 1 })
    val d = awaitPointerEventScope { 1 }.toString()
    val e = awaitPointerEventScope { 1 } + 1
    var f = awaitPointerEventScope { 1 }
    f = awaitPointerEventScope { 2 }
    val g = run { awaitPointerEventScope { 1 } }
    val h = if (true) awaitPointerEventScope { 1 } else 0
    val i: Int by lazy { 1 }
    val j = awaitPointerEventScope l@{ 1 }
    val (k, m) = awaitPointerEventScope { 1 to 2 }
    val n = awaitPointerEventScope { 1 } ?: 2
    val o = try { awaitPointerEventScope { 1 } } finally {}
}

suspend fun PointerInputScope.ret(): Int = awaitPointerEventScope { 1 }
suspend fun PointerInputScope.ret2(): Int { return awaitPointerEventScope { 1 } }
suspend fun PointerInputScope.ret3(): Int { return (awaitPointerEventScope { 1 }) }
suspend fun PointerInputScope.ret4(): Unit { awaitPointerEventScope { } }

fun Modifier.mod() = pointerInput(Unit) {
    val a = awaitPointerEventScope { 1 }
    awaitPointerEventScope { 1 }
}

class Node {
    val handler: suspend PointerInputScope.() -> Unit = {
        awaitPointerEventScope { }
    }
    val handler2: (suspend PointerInputScope.() -> Unit)? = {
        awaitPointerEventScope { }
    }
    val handler3 = { scope: PointerInputScope ->
        suspend { scope.awaitPointerEventScope { } }
    }
}

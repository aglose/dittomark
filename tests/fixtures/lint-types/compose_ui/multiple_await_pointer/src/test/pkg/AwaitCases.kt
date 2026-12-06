package test.pkg

import android.annotation.SuppressLint
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch

fun badTwoInPointerInput(): Modifier = Modifier.pointerInput(Unit) {
    awaitPointerEventScope { }
    awaitPointerEventScope { }
}

suspend fun PointerInputScope.badInHelper() {
    awaitPointerEventScope { }
    awaitPointerEventScope { }
}

fun badWithCoroutineScope(): Modifier = Modifier.pointerInput(Unit) {
    coroutineScope {
        launch {
            awaitPointerEventScope { }
        }
    }
    awaitPointerEventScope { }
}

fun badInBranches(flag: Boolean): Modifier = Modifier.pointerInput(Unit) {
    if (flag) {
        awaitPointerEventScope { }
    } else {
        awaitPointerEventScope { }
    }
}

fun goodSingle(): Modifier = Modifier.pointerInput(Unit) {
    awaitPointerEventScope { }
}

fun goodChained(): Modifier = Modifier
    .pointerInput(Unit) {
        awaitPointerEventScope { }
    }
    .pointerInput(Unit) {
        awaitPointerEventScope { }
    }

fun goodSeparate() {
    val m1 = Modifier.pointerInput(Unit) {
        awaitPointerEventScope { }
    }
    val m2 = Modifier.pointerInput(Unit) {
        awaitPointerEventScope { }
    }
}

fun localVarBoundary(): Modifier = Modifier.pointerInput(Unit) {
    val a = awaitPointerEventScope { 1 }
    val b = awaitPointerEventScope { 2 }
}

@Suppress("MultipleAwaitPointerEventScopes")
fun suppressedMultiple(): Modifier = Modifier.pointerInput(Unit) {
    awaitPointerEventScope { }
    awaitPointerEventScope { }
}

@SuppressLint("MultipleAwaitPointerEventScopes")
fun suppressedLintMultiple(): Modifier = Modifier.pointerInput(Unit) {
    awaitPointerEventScope { }
    awaitPointerEventScope { }
}

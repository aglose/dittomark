package fixtures.remembercontentmissing

import androidx.compose.runtime.Composable

// Outside of a composable: not reported.
val mco = movableContentOf { Text("X") }

fun notComposable() {
    val something = movableContentOf { Text("X") }
}

// From the original's tests.
@Composable
fun MyComposable() {
    val something = movableContentOf { Text("X") }
}

@Composable
fun MyComposable2() {
    val something = movableContentWithReceiverOf { Text("X") }
}

@Composable
fun Remembered() {
    val a = remember { movableContentOf { Text("X") } }
    val b = remember { movableContentWithReceiverOf { Text("X") } }
    val c = retain { movableContentOf { Text("X") } }
    val d = rememberSaveable { movableContentWithReceiverOf { Text("X") } }
    val e = rememberFoo(movableContentOf { Text("X") })
    val f = remember(key) { listOf(movableContentOf { Text("X") }) }
}

// Anything that is not a `remember…` / `retain` call between the call and the function.
@Composable
fun NotRemembered() {
    val a = Remember { movableContentOf { Text("X") } }
    val b = retained { movableContentOf { Text("X") } }
    val c = foo.remember { movableContentOf { Text("X") } }
    val d = run { movableContentOf { Text("X") } }
    val e = movableContentOf { Text("X") }.let { it }
    val f = foo.movableContentOf { Text("X") }
    val g = movableContentOf<Int> { Text("X") }
}

// The callee's text must be the name exactly.
@Composable
fun Qualified() {
    val a = androidx.compose.runtime.movableContentOf { Text("X") }
    val b = (movableContentOf) { Text("X") }
}

// Default values, nested functions, classes and lambdas are inside the function too; a call
// in a composable nested in another is reported for each.
@Composable
fun Outer(content: Any = movableContentOf { Text("X") }) {
    @Composable
    fun Inner() {
        val a = movableContentOf { Text("X") }
    }
    fun plainLocal() {
        val b = movableContentOf { Text("X") }
    }
    val c = object {
        val d = movableContentOf { Text("X") }
    }
    LaunchedEffect(Unit) { movableContentOf { Text("X") } }
    remember {
        @Composable
        fun InRemember() {
            val e = movableContentOf { Text("X") }
        }
    }
}

class Holder @Composable constructor() {
    @Composable
    fun Member() {
        movableContentOf { Text("X") }
    }
}

@Composable
@Suppress("RememberContentMissing")
fun Suppressed() {
    val something = movableContentOf { Text("X") }
}

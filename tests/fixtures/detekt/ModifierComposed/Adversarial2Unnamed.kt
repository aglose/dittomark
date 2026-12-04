package p

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

class Holder {
    /** Doc on a constructor. */
    @Composable
    constructor(x: Int) {
        Text("a")
        Text("b")
    }

    // A plain comment above.
    @Composable constructor(y: String) : this(1) {
        Text(y)
    }
}

class Primary @Composable constructor(val x: Int) {
    init { }
}

@Composable
fun Host() {
    // comment before an anonymous function
    @Composable
    fun() {
        Text("a")
        Text("b")
    }
    val f = @Composable fun() {
        Text("c")
        Text("d")
    }
    Row(modifier = Modifier) {}
}

val g = @Composable fun() {
    Text("c")
    Text("d")
}

/** doc */
@Composable
fun `Weird Name`() {
    Text("a")
    Text("b")
}

fun Modifier.composedThing(): Modifier = composed { this }

val h = fun Modifier.() = composed { this }

val i = fun Modifier.(): Modifier { return composed { this } }

class Wrap {
    val q = object {
        @Composable
        fun Inner() {
            Text("x")
            Text("y")
        }
    }
}

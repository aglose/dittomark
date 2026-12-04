package p

import androidx.compose.runtime.Composable

val a = /** doc */ @Composable fun() {
    Box("a")
}

val b = // line comment
    @Composable fun() { Box("b") }

fun host() {
    /** doc for local */
    @Composable
    fun Local() { Box("c") }

    /* block */ @Composable fun() { Box("d") }

    // plain
    @Composable fun Local2() { Box("e") }

    foo(@Composable fun() { Box("f") })
    foo(/** doc */ @Composable fun() { Box("g") })
}

class K {
    /**
     * Doc.
     */
    @Composable
    private constructor() { Box("h") }

    @Composable protected constructor(x: Int) : this() { Box("i") }

    // c1
    /** doc */
    // c2
    @Composable
    fun Member() { Box("j") }
}

class P /** doc */ @Composable private constructor(val u: Unit = Box("k"))

@Composable
context(a: A)
fun WithCtx() { Box("l") }

/** doc */
context(a: A) @Composable
fun WithCtx2() { Box("m") }

context() @Composable
fun EmptyCtx() { Box("n"); Box("o") }

@Composable context()
fun EmptyCtx2() { Box("n"); Box("o") }

/** d */
context() @Composable
fun EmptyCtx3() { Box("n"); Box("o") }

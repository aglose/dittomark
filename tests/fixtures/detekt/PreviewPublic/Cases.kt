package fixtures.previewpublic

import androidx.compose.runtime.Composable

// From the original's tests.
@Composable
fun MyComposable() { }

@Preview
@Composable
fun MyComposable2() { }

@CombinedPreviews
@Composable
fun MyComposable3() { }

@Preview
@Composable
private fun MyComposable4(user: User) { }

@CombinedPreviews
@Composable
internal fun MyComposable5(user: User) { }

// Visibility is the modifier's; `public` is public.
@Preview
@Composable
public fun ExplicitPublic() { }

/** Doc. */
@Preview
@Composable
fun Documented() { }

@Preview
@Composable
expect fun Expected()

@Preview
fun NotComposable() { }

@Composable
@PreviewWrapper(Theme::class)
fun Wrapped() { }

@[Preview Composable]
fun Grouped() { }

@androidx.compose.ui.tooling.preview.Preview
@Composable
fun QualifiedPreview() { }

@Preview
@androidx.compose.runtime.Composable
fun QualifiedComposable() { }

private class Container {
    @Preview
    @Composable
    fun InPrivateClass() { }

    @Preview
    @Composable
    protected fun Protected() { }

    companion object {
        @Preview
        @Composable
        fun InCompanion() { }
    }
}

enum class E {
    A {
        @Preview
        @Composable
        fun InEnumEntry() { }
    };
}

interface I {
    @Preview
    @Composable
    fun InInterface()
}

// Local functions, and members of local classes and of object literals in functions or
// property initializers, are not public.
@Composable
fun Host() {
    @Preview
    @Composable
    fun Local() { }

    class LocalClass {
        @Preview
        @Composable
        fun InLocalClass() { }
    }

    run {
        class InLambda {
            @Preview
            @Composable
            fun InClassInLambda() { }
        }
    }
}

val literal = object {
    @Preview
    @Composable
    fun InObjectLiteral() { }
}

class WithInit {
    init {
        class InInit {
            @Preview
            @Composable
            fun InClassInInit() { }
        }
    }

    val x = object {
        @Preview
        @Composable
        fun InMemberObjectLiteral() { }
    }
}

val anonymous = @Preview @Composable fun() { }

class Ctor @Preview @Composable constructor()

class Ctor2 {
    // A comment.
    @Preview
    @Composable
    constructor(x: Int)
}

@Preview
@Composable
@Suppress("PreviewPublic")
fun Suppressed() { }

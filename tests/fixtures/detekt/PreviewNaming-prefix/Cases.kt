package fixtures.previewnaming

import androidx.compose.runtime.Composable

// From the original's tests.
@Preview
@Composable
fun A() { }

@Preview
@Composable
fun APreview() { }

@Preview
@Composable
fun PreviewA() { }

@Preview
@Composable
fun BananaPreviewPotato() { }

@Preview
@PreviewWrapper(CustomThemeWrapper::class)
@Composable
fun SomeFeatureListEmpty() { }

@Preview
@PreviewWrapperProvider(CustomThemeWrapper::class)
@Composable
fun SomeFeatureListLoaded() { }

// Only composables with a preview annotation; names are case-sensitive.
@Preview
fun NotComposable() { }

@Composable
fun NotPreview() { }

@CombinedPreviews
@Composable
private fun Combinedpreview() { }

@Preview
@Composable
fun `Backticked Preview`() { }

/** Doc. */
@Preview
@Composable
fun Documented() { }

class Holder {
    @Preview
    @Composable
    fun Member() { }

    @Composable
    fun Host() {
        @Preview
        @Composable
        fun Local() { }
    }
}

class Ctor @Preview @Composable constructor()

class PreviewCtor @Preview @Composable constructor()

val anonymous = @Preview @Composable fun() { }

val anonymous2 = listOf(
    // A comment.
    @Preview @Composable fun() { },
)

val anonymous3 =
    // A comment.
    @Preview @Composable fun() { }

val anonymous4 = run {
    /** Doc. */
    @Preview @Composable fun() { }
}

val anonymous5 =
    /** Doc. */
    @Preview @Composable fun() { }

fun statements() {
    // A comment.
    @Preview @Composable fun() { }

    foo(
        /** Doc. */
        @Preview @Composable fun() { },
    )
}

@Preview
@Composable
@Suppress("PreviewNaming")
fun Suppressed() { }

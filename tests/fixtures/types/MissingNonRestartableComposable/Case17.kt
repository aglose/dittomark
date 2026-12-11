package case17

import androidx.compose.runtime.Composable

// Look-alikes of compose's annotations declared here: they are not compose's.
annotation class NonRestartableComposable
annotation class NonSkippableComposable
annotation class ExplicitGroupsComposable
annotation class ReadOnlyComposable

@Composable
fun Content() {}

@Composable
@NonRestartableComposable
fun LocalNonRestartable() = Content()

@Composable
@NonSkippableComposable
fun LocalNonSkippable() = Content()

@Composable
@ExplicitGroupsComposable
fun LocalExplicitGroups() = Content()

@Composable
@ReadOnlyComposable
fun LocalReadOnly() = Content()

@androidx.compose.runtime.Composable
fun FullyQualified() = Content()

@androidx.compose.runtime.NonRestartableComposable
@Composable
fun FullyQualifiedNonRestartable() = Content()

/**
 * A documented wrapper.
 */
@Composable
fun Documented() = Content()

// A commented wrapper.
@Composable
internal fun Commented() {
    Content()
}

@Composable
private fun PrivateWrapper(): Unit = Content()

@Composable
fun ReturnWrapper() {
    return Content()
}

@Composable
fun TwoStatements() {
    Content()
    Content()
}

@Composable
fun Empty() {}

fun plain() {}

@Composable
fun NotComposableChild() = plain()

fun NotAnnotated() = Content()

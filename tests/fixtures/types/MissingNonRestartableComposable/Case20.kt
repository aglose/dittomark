package case20

import androidx.compose.runtime.Composable
import androidx.compose.runtime.NonRestartableComposable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun Content() {}

@Composable
fun Child(value: Int) {}

val BlockGetter: Unit
    @Composable
    get() {
        Content()
    }

val NonRestartableGetter: Unit
    @Composable
    @NonRestartableComposable
    get() = Content()

val ReadOnlyGetter: Unit
    @Composable
    @ReadOnlyComposable
    get() = Content()

inline val InlineGetter: Unit
    @Composable
    get() = Content()

val NotComposableGetter: Unit
    get() = Unit

val ArgumentGetter: Unit
    @Composable
    get() = Child(1)

class Holder(val size: Int) {
    val MemberGetter: Unit
        @Composable
        get() = Content()

    val SizeGetter: Unit
        @Composable
        get() = Child(size)
}

open class OpenHolder {
    open val OpenGetter: Unit
        @Composable
        get() = Content()
}

interface Contract {
    val InterfaceGetter: Unit
        @Composable
        get() = Content()
}

@Composable
fun Locals() {
    val local: Unit
        @Composable
        get() = Content()
}

val Unknown
    @Composable
    get() = Content()

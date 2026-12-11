package advshared

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.compositionLocalOf

// Declarations the adversarial cases use from another file.

val LocalShared = compositionLocalOf { 0 }

@Composable
fun SharedEmitter() {
    SharedEmitter2()
}

@Composable
fun SharedEmitter2() {
}

@ReadOnlyComposable
@Composable
fun sharedReadOnly(): Int = LocalShared.current

val sharedComposableProp: Int
    @Composable get() = LocalShared.current

val sharedReadOnlyProp: Int
    @ReadOnlyComposable
    @Composable
    get() = LocalShared.current

fun plainHelper(): Int = 1

val plainProp: Int get() = 2

val plainField: Int = 3

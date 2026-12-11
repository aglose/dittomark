package adv1

import advshared.SharedEmitter
import advshared.sharedComposableProp
import advshared.sharedReadOnly
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun CrossFile(): Int {
    SharedEmitter()
    return 1
}

@ReadOnlyComposable
@Composable
fun CrossFileOk(): Int = sharedReadOnly()

@ReadOnlyComposable
@Composable
fun CrossFileProp(): Int = sharedComposableProp

@ReadOnlyComposable
@Composable
fun FirstOfTwo(): Int {
    val a = sharedComposableProp
    SharedEmitter()
    return a
}

@ReadOnlyComposable
@Composable
fun InsideIf(flag: Boolean): Int {
    if (flag) SharedEmitter()
    return 1
}

@ReadOnlyComposable
@Composable
fun InArgument(): Int = maxOf(sharedReadOnly(), sharedComposableProp)

@ReadOnlyComposable
@Composable
fun NestedCalls(): String = listOf(SharedEmitter()).toString()

fun provider(): @Composable () -> Unit = {}

@ReadOnlyComposable
@Composable
fun CallsProvider() {
    provider()
}

@ReadOnlyComposable
@Composable
fun Local() {
    @Composable
    fun Inner() {
    }
    Inner()
}

val readOnlyGetterInvalid: Int
    @ReadOnlyComposable
    @Composable
    get() {
        SharedEmitter()
        return 1
    }

@ReadOnlyComposable
@androidx.compose.runtime.Composable
fun FullyQualified() {
    SharedEmitter()
}

@ReadOnlyComposable
@Composable
fun InLet(value: String?): Int {
    value?.let { SharedEmitter() }
    return 2
}

@ReadOnlyComposable
@Composable
fun InTemplate(): String = "${sharedComposableProp}"

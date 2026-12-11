// allows explicitly qualified context receiver calls inside local functions and deferred lambdas
package c022

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

class Foo

context(CoroutineScope)
fun Foo.update() = Unit

fun register(callback: () -> Unit) = Unit

@Composable
fun Example(foo: Foo) {
    LaunchedEffect("local") {
        fun helper() {
            foo.update()
        }
    }
    LaunchedEffect("deferred") {
        register {
            foo.update()
        }
    }
}

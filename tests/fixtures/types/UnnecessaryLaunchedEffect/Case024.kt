// allows explicitly qualified properties with LaunchedEffect CoroutineScope context receivers
package c024

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

class Foo

context(CoroutineScope)
val Foo.ready: Boolean get() = true

fun consume(value: Boolean) = Unit

@Composable
fun Example(foo: Foo) {
    LaunchedEffect(Unit) {
        consume(foo.ready)
    }
}

// allows explicitly qualified calls with LaunchedEffect CoroutineScope context receivers
package c021

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

class Foo

context(CoroutineScope)
fun Foo.update() = Unit

@Composable
fun Example(foo: Foo) {
    LaunchedEffect(Unit) {
        foo.update()
    }
}

// allows delegated properties with suspend convention calls
package c051

import androidx.compose.runtime.*
import kotlin.reflect.KProperty

class Delegate {
    suspend operator fun getValue(thisRef: Any?, property: KProperty<*>): String = "value"
}

fun consume(value: String) = Unit

@Composable
fun Example() {
    LaunchedEffect(Unit) {
        val result by Delegate()
        consume(result)
    }
}

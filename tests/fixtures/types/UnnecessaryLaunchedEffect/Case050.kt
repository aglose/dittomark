// reports explicit CoroutineScope receivers in delegated property syntax
package c050

import androidx.compose.runtime.*
import kotlin.reflect.KProperty
import kotlinx.coroutines.CoroutineScope

operator fun CoroutineScope.getValue(thisRef: Any?, property: KProperty<*>): String = "value"
fun consume(value: String) = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect(Unit) {
        val result by scope
        consume(result)
    }
}

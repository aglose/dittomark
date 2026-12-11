// reports explicit CoroutineScope receivers in operator syntax
package c046

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

operator fun CoroutineScope.plus(value: String) = Unit
operator fun CoroutineScope.get(index: Int) = Unit
operator fun CoroutineScope.unaryPlus() = Unit

@Composable
fun Example(scope: CoroutineScope) {
    LaunchedEffect("binary") {
        scope + "value"
    }
    LaunchedEffect("array") {
        scope[0]
    }
    LaunchedEffect("unary") {
        +scope
    }
}

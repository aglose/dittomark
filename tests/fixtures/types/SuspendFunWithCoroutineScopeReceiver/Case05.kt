package c5
import kotlinx.coroutines.CoroutineScope
fun outer() { suspend fun CoroutineScope.nested() {} }

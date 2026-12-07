package c7
import kotlinx.coroutines.*

fun notATest() {
    CoroutineScope(Dispatchers.Default).launch { }
}

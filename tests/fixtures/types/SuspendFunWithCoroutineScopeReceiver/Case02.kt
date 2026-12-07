package c2
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.GlobalScope
class MyScope : CoroutineScope by GlobalScope
suspend fun MyScope.bar() {}

package c27

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

inline fun inlineFun(lambda: () -> Unit) = lambda()

suspend fun test() {
    inlineFun { Thread.sleep(1000L) }
}

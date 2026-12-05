package c8

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

inline fun bar(crossinline lambda: () -> Unit) {
    lambda()
}
fun foo() {
    CoroutineScope(Dispatchers.IO).launch {
        bar {
            Thread.sleep(1000L)
        }
    }
}

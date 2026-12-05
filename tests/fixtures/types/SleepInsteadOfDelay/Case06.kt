package c6

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async

fun bar(lambda: () -> Unit) {
    lambda()
}
fun foo() {
    CoroutineScope(Dispatchers.IO).async {
        bar {
            Thread.sleep(1000L)
        }
    }
}

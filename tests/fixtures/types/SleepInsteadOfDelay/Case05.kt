package c5

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async

fun foo() {
    CoroutineScope(Dispatchers.IO).async {
        Thread.sleep(1000L)
    }
}

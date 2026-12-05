package c4

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

fun foo() {
    CoroutineScope(Dispatchers.IO).launch {
        Thread.sleep(1000L)
    }
}

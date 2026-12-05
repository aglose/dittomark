package c35

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

suspend fun test() {
    val bool = false
    for (i in 1..2) {
        Thread.sleep(1000L)
    }
}

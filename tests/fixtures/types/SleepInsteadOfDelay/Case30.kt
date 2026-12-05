package c30

import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

suspend fun test() {
    GlobalScope.launch {
        Thread.sleep(1000)
    }
}

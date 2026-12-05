package c20

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

fun test() {
    GlobalScope.launch { 
        withContext(Dispatchers.IO) {
            Thread.sleep(1000L)
        }
    }
}

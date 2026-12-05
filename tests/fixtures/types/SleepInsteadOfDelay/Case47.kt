package c47

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

fun test() {
    GlobalScope.launch {
        val localLambda: suspend () -> Unit = {
            Thread.sleep(1000)
        }
    }
}

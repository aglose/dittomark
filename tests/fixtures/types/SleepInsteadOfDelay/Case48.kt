package c48

import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

suspend fun test() {
    GlobalScope.launch {
        val localLambda: () -> Unit = {
            Thread.sleep(1000)
        }
    }
}

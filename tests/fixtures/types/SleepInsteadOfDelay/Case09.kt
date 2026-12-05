package c9

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.async
import kotlinx.coroutines.delay

fun customAsync(lambda: CoroutineScope.() -> Unit) {
    MainScope().lambda()
}
fun foo() {
    customAsync {
        Thread.sleep(1000L)
    }
}
